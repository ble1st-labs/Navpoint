#!/usr/bin/env python3
"""Standard-library tests for job-driven schemas and generic anchor validation."""
from __future__ import annotations

import copy
import json
import sys
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
SCRIPT_DIR = Path(__file__).resolve().parent
if str(SCRIPT_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPT_DIR))

import assembly_audit
import validate as asset_validator
from job_schema import (
    SchemaError,
    load_expectations,
    merge_hardpoint_definition,
    role_in_family,
    role_matches,
)
from simulation import load_hardpoints

REFERENCE_DIR = SCRIPT_DIR / "jobs" / "reference"
ARCHIVE_REFERENCE_DIR = SCRIPT_DIR / "jobs-old" / "reference"
EXAMPLE_DIR = SCRIPT_DIR / "schema_examples"


def read_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def reference_job(filename: str) -> dict:
    return read_json(REFERENCE_DIR / filename)


def archived_reference_job(filename: str) -> dict:
    return read_json(ARCHIVE_REFERENCE_DIR / filename)


def example_job(filename: str) -> dict:
    return read_json(EXAMPLE_DIR / filename)


def fake_analysis(nodes: list[dict], parents: dict[int, int]):
    """Build only the GLB analysis state needed by validate_glb_anchors."""
    analysis = object.__new__(asset_validator.GLB)
    analysis.nodes = nodes
    analysis.parents = parents
    analysis.worlds = {}
    analysis.mesh_reports = []

    def visit(index: int, parent_matrix):
        world = asset_validator.mat_mul(parent_matrix, asset_validator.local_matrix(nodes[index]))
        analysis.worlds[index] = world
        for child, parent in parents.items():
            if parent == index:
                visit(child, world)

    for index in range(len(nodes)):
        if index not in parents:
            visit(index, asset_validator.IDENTITY)
    return analysis


def root_node(asset_id: str) -> dict:
    return {
        "name": f"ASSET__{asset_id}",
        "extras": {"navpoint_role": "asset_root", "asset_id": asset_id},
    }


def mount_node(spec: dict) -> dict:
    return {
        "name": spec["id"],
        "translation": spec["local_position"],
        "rotation": spec["local_rotation_quaternion_xyzw"],
        "extras": {"navpoint_role": "mount", **spec["properties"]},
    }


def muzzle_node(spec: dict) -> dict:
    return {
        "name": spec["id"],
        "translation": spec["local_position"],
        "rotation": spec["local_rotation_quaternion_xyzw"],
        "extras": {
            "navpoint_role": "muzzle",
            "muzzle_id": spec["id"],
            "local_direction": spec["local_direction"],
            "muzzle_role": spec["role"],
            "transform_source": spec["transform_source"],
            **spec.get("properties", {}),
        },
    }


class JobSchemaTests(unittest.TestCase):
    def test_all_reference_jobs_are_explicit_and_strict(self):
        jobs = [archived_reference_job("ship_m2_standard.json")] + [reference_job(name) for name in (
            "turret_pulse_s.json", "turret_pulse_m.json", "turret_pulse_l.json",
        )]
        expectations = [load_expectations(job) for job in jobs]
        standard = expectations[0]
        self.assertEqual([item["id"] for item in standard["hardpoints"]], [
            "standard_fixed_forward", "standard_external_fixed", "standard_rotating_turret",
        ])
        self.assertEqual(standard["debug_hardpoint_labels"], ["F0", "F1", "T0"])
        self.assertTrue(all(item["transform_source"] == "simulation_definition" for item in standard["hardpoints"]))
        self.assertEqual([len(item["pivots"]) for item in expectations[1:]], [2, 2, 2])
        self.assertEqual([len(item["muzzles"]) for item in expectations[1:]], [1, 2, 4])
        self.assertEqual(expectations[2]["assembly_rules"][0]["count"], 2)
        self.assertEqual(expectations[3]["assembly_rules"][0]["count"], 4)
        self.assertEqual(expectations[3]["assembly_rules"][1]["type"], "unique_muzzle_positions")

    def test_schema_examples_cover_concept_fixed_utility_and_starter(self):
        paths = sorted(EXAMPLE_DIR.glob("*.schema-example.json"))
        self.assertEqual(len(paths), 4)
        parsed = {}
        for path in paths:
            job = read_json(path)
            self.assertTrue(job["schema_example"])
            self.assertTrue(job["do_not_build"])
            parsed[path.name] = load_expectations(job)
        concept = parsed["concept_ship.schema-example.json"]
        self.assertEqual(concept["hardpoint_mode"], "catalog_proposal")
        self.assertEqual(concept["hardpoints"][0]["transform_source"], "catalog_proposal")
        self.assertNotIn("simulation_definition", concept["hardpoints"][0])
        self.assertEqual(concept["debug_hardpoint_labels"], ["U0"])
        fixed = parsed["fixed_weapon.schema-example.json"]
        self.assertEqual(fixed["pivots"], [])
        self.assertEqual(len(fixed["muzzles"]), 2)
        utility = parsed["utility_module.schema-example.json"]
        self.assertEqual(utility["pivots"][0]["role"], "pivot_slew")
        self.assertEqual(len(utility["anchors"]), 1)
        self.assertEqual(utility["muzzles"], [])
        starter = parsed["rotating_missile_launcher.schema-example.json"]
        self.assertEqual(len(starter["pivots"]), 1)
        self.assertEqual(len(starter["muzzles"]), 2)

    def test_merge_preserves_simulation_and_concept_provenance(self):
        standard_job = archived_reference_job("ship_m2_standard.json")
        definition = load_hardpoints(
            standard_job["simulation"]["path"], standard_job["simulation"]["hardpoints_symbol"]
        )[0]
        merged, expected = merge_hardpoint_definition(standard_job, definition)
        self.assertEqual(merged["transform_source"], "simulation_definition")
        self.assertEqual(merged["simulation_definition"], expected["simulation_definition"])
        self.assertTrue(merged["physical_socket_required"])
        concept_job = example_job("concept_ship.schema-example.json")
        merged, _ = merge_hardpoint_definition(concept_job, concept_job["hardpoints"][0])
        self.assertEqual(merged["transform_source"], "catalog_proposal")
        self.assertEqual(merged["catalog_proposal"], "ConceptScout.DorsalUtility")
        self.assertNotIn("simulation_definition", merged)
        tampered = copy.deepcopy(concept_job["hardpoints"][0])
        tampered["transform_source"] = "simulation_definition"
        with self.assertRaises(SchemaError):
            merge_hardpoint_definition(concept_job, tampered)

    def test_missing_family_or_budget_is_an_error(self):
        fixed = example_job("fixed_weapon.schema-example.json")
        missing_pivots = copy.deepcopy(fixed)
        del missing_pivots["validation"]["pivots"]
        with self.assertRaises(SchemaError):
            load_expectations(missing_pivots)
        missing_budget = copy.deepcopy(fixed)
        del missing_budget["validation"]["budget"]
        with self.assertRaises(SchemaError):
            load_expectations(missing_budget)

    def test_concept_cannot_be_mislabeled_as_simulation(self):
        concept = example_job("concept_ship.schema-example.json")
        concept["hardpoints"][0]["transform_source"] = "simulation_definition"
        with self.assertRaises(SchemaError):
            load_expectations(concept)

    def test_simulation_rules_must_match_rust_ids(self):
        standard = archived_reference_job("ship_m2_standard.json")
        standard["validation"]["hardpoint_rules"].pop()
        with self.assertRaises(SchemaError):
            load_expectations(standard)

    def test_standard_recesses_are_explicit_and_frame_local(self):
        expectations = load_expectations(archived_reference_job("ship_m2_standard.json"))
        self.assertEqual([item["id"] for item in expectations["recesses"]], [
            "standard_fixed_forward_mouth",
            "standard_external_fixed_wingtip",
            "standard_rotating_turret_deck",
        ])
        self.assertTrue(all(item["lods"] == ["LOD0", "LOD1", "LOD2"] for item in expectations["recesses"]))
        self.assertEqual(expectations["recesses"][2]["axis"], "Y")
        self.assertEqual(load_expectations(example_job("fixed_weapon.schema-example.json"))["recesses"], [])

    def test_recess_rejects_unknown_frame_shape_and_dimensions(self):
        job = archived_reference_job("ship_m2_standard.json")
        unknown = copy.deepcopy(job)
        unknown["validation"]["recesses"][0]["hardpoint_id"] = "missing_frame"
        with self.assertRaises(SchemaError):
            load_expectations(unknown)
        bad_shape = copy.deepcopy(job)
        bad_shape["validation"]["recesses"][0]["shape"] = "sphere"
        with self.assertRaises(SchemaError):
            load_expectations(bad_shape)
        bad_size = copy.deepcopy(job)
        bad_size["validation"]["recesses"][0]["size"][0] = 0.0
        with self.assertRaises(SchemaError):
            load_expectations(bad_size)

    def test_debug_labels_come_from_job_not_global_list(self):
        concept = example_job("concept_ship.schema-example.json")
        concept["hardpoints"][0]["debug"]["label"] = "X7"
        expectations = load_expectations(concept)
        self.assertEqual(expectations["debug_hardpoint_labels"], ["X7"])

    def test_unknown_fields_and_assembly_rules_are_errors(self):
        fixed = example_job("fixed_weapon.schema-example.json")
        unknown_field = copy.deepcopy(fixed)
        unknown_field["validation"]["implicit_turret"] = True
        with self.assertRaises(SchemaError):
            load_expectations(unknown_field)
        unknown_rule = copy.deepcopy(fixed)
        unknown_rule["validation"]["assembly_rules"] = [{"type": "guess_geometry"}]
        with self.assertRaises(SchemaError):
            load_expectations(unknown_rule)

    def test_unknown_or_valueless_required_extra_is_an_error(self):
        concept = example_job("concept_ship.schema-example.json")
        unknown = copy.deepcopy(concept)
        unknown["hardpoints"][0]["required_extras"].append("transform_sorce")
        with self.assertRaises(SchemaError):
            load_expectations(unknown)
        missing_value = copy.deepcopy(concept)
        del missing_value["hardpoints"][0]["source_symbol"]
        missing_value["hardpoints"][0]["required_extras"].append("source_symbol")
        with self.assertRaises(SchemaError):
            load_expectations(missing_value)

    def test_undeclared_debug_preview_is_an_error(self):
        fixed = example_job("fixed_weapon.schema-example.json")
        fixed["previews"] = [{"view": "debug_hardpoints", "path": "example-only.png"}]
        with self.assertRaises(SchemaError):
            load_expectations(fixed)

    def test_non_numeric_property_lists_use_equality(self):
        self.assertTrue(asset_validator._extra_equal(["power", "data"], ["power", "data"]))
        self.assertFalse(asset_validator._extra_equal(["power"], ["data"]))

    def test_generic_role_matching(self):
        self.assertTrue(role_in_family("pivot_slew", "pivots"))
        self.assertTrue(role_in_family("pivot", "pivots"))
        self.assertFalse(role_in_family("yaw", "pivots"))
        self.assertTrue(role_matches("pivot_slew", "pivot_*"))
        self.assertFalse(role_matches("mount", "pivot_*"))

    def test_fixed_weapon_glb_needs_no_pivots_and_rejects_unexpected_one(self):
        job = example_job("fixed_weapon.schema-example.json")
        expectations = load_expectations(job)
        asset_id = job["asset_id"]
        nodes = [root_node(asset_id), mount_node(expectations["mounts"][0])]
        nodes.extend(muzzle_node(spec) for spec in expectations["muzzles"])
        parents = {1: 0, 2: 1, 3: 1}
        checks = asset_validator.Checks()
        asset_validator.validate_glb_anchors(
            {"asset_id": asset_id}, expectations, {"LOD0": fake_analysis(nodes, parents)}, checks
        )
        self.assertEqual(checks.errors, [])
        nodes.append({
            "name": "PIVOT_YAW",
            "extras": {"navpoint_role": "pivot_yaw"},
        })
        parents[4] = 1
        checks = asset_validator.Checks()
        asset_validator.validate_glb_anchors(
            {"asset_id": asset_id}, expectations, {"LOD0": fake_analysis(nodes, parents)}, checks
        )
        self.assertTrue(any("exact job pivots frame set" in error for error in checks.errors))

    def test_utility_custom_pivot_and_anchor_glb(self):
        job = example_job("utility_module.schema-example.json")
        expectations = load_expectations(job)
        asset_id = job["asset_id"]
        pivot = expectations["pivots"][0]
        anchor = expectations["anchors"][0]
        nodes = [
            root_node(asset_id),
            mount_node(expectations["mounts"][0]),
            {
                "name": pivot["id"],
                "translation": pivot["local_position"],
                "rotation": pivot["local_rotation_quaternion_xyzw"],
                "extras": {
                    "navpoint_role": pivot["role"],
                    "axis": pivot["axis"],
                    "limit_min": pivot["min"],
                    "limit_max": pivot["max"],
                    "rest": pivot["rest"],
                    "limit_source": pivot["source"],
                    "angle_convention": pivot["convention"],
                },
            },
            {
                "name": anchor["id"],
                "translation": anchor["local_position"],
                "rotation": anchor["local_rotation_quaternion_xyzw"],
                "extras": {
                    "navpoint_role": "anchor",
                    "local_direction": anchor["local_direction"],
                    **anchor["properties"],
                },
            },
        ]
        checks = asset_validator.Checks()
        asset_validator.validate_glb_anchors(
            {"asset_id": asset_id}, expectations,
            {"LOD0": fake_analysis(nodes, {1: 0, 2: 1, 3: 1})}, checks,
        )
        self.assertEqual(checks.errors, [])

    def _capsule_review_job(self) -> dict:
        job = archived_reference_job("ship_m2_standard.json")
        job["validation"]["anchors"].append({
            "id": "escape_capsule",
            "role": "anchor",
            "parent": None,
            "local_position": [0.0, 1.2, -2.0],
            "local_rotation_quaternion_xyzw": [0.0, 0.0, 0.0, 1.0],
            "local_direction": [0.0, 0.0, -1.0],
            "properties": {
                "anchor_type": "escape_capsule",
                "transform_source": "catalog_proposal",
                "debug_label": "E0",
            },
        })
        job["validation"]["recesses"].append({
            "id": "capsule_mouth",
            "anchor_id": "escape_capsule",
            "shape": "box",
            "center": [0.0, -0.3, 0.0],
            "size": [2.2, 0.6, 3.8],
            "targets": ["HULL__Main"],
            "lods": ["LOD0", "LOD1", "LOD2"],
        })
        job["validation"]["required_views"].extend([
            "capsule_closeup", "capsule_separated", "debug_collision_separated",
        ])
        job["capsule_review"] = {
            "anchor_id": "escape_capsule",
            "separation_direction": [0.0, 1.0, 0.0],
            "travel": 6.0,
            "sample_fractions": [0.25, 0.5, 1.0],
            "required_separated_parts": ["SEPARATED__Bulkhead"],
        }
        return job

    def test_anchor_recess_and_capsule_review_are_explicit(self):
        expectations = load_expectations(self._capsule_review_job())
        recess = expectations["recesses"][-1]
        self.assertEqual(recess["anchor_id"], "escape_capsule")
        self.assertNotIn("hardpoint_id", recess)
        self.assertEqual(expectations["capsule_review"]["separation_direction"], [0.0, 1.0, 0.0])
        self.assertEqual(expectations["debug_anchor_labels"], ["E0"])

    def test_anchor_recess_rejects_ambiguous_or_unknown_frames(self):
        ambiguous = self._capsule_review_job()
        ambiguous["validation"]["recesses"][-1]["hardpoint_id"] = "standard_fixed_forward"
        with self.assertRaises(SchemaError):
            load_expectations(ambiguous)
        unknown = self._capsule_review_job()
        unknown["validation"]["recesses"][-1]["anchor_id"] = "missing_anchor"
        with self.assertRaises(SchemaError):
            load_expectations(unknown)

    def test_capsule_review_rejects_missing_views_and_conflicting_audits(self):
        missing_views = self._capsule_review_job()
        missing_views["validation"]["required_views"].remove("capsule_separated")
        with self.assertRaises(SchemaError):
            load_expectations(missing_views)
        conflicting = self._capsule_review_job()
        conflicting["closed_assembly_review"] = True
        with self.assertRaises(SchemaError):
            load_expectations(conflicting)
        bad_direction = self._capsule_review_job()
        bad_direction["capsule_review"]["separation_direction"] = [0.0, 2.0, 0.0]
        with self.assertRaises(SchemaError):
            load_expectations(bad_direction)

    def test_standalone_closed_review_and_anchor_debug_label(self):
        job = example_job("utility_module.schema-example.json")
        job["closed_assembly_review"] = True
        job["validation"]["debug_anchors"] = {"direction": "-Z"}
        job["validation"]["required_views"].append("debug_anchors")
        with self.assertRaises(SchemaError):
            load_expectations(job)
        job["validation"]["anchors"][0]["properties"]["debug_label"] = "E0"
        expectations = load_expectations(job)
        self.assertTrue(expectations["closed_assembly_review"])
        self.assertEqual(expectations["debug_anchor_labels"], ["E0"])

    def test_loft_recess_sections_are_validated(self):
        job = self._capsule_review_job()
        recess = job["validation"]["recesses"][-1]
        recess["shape"] = "loft_z"
        del recess["center"], recess["size"]
        recess["sections"] = [
            {"z": -1.0, "hx": 0.5, "hy": 0.4, "cy": -0.2},
            {"z": 1.0, "hx": 0.8, "hy": 0.4, "cy": -0.2},
        ]
        expectations = load_expectations(job)
        self.assertEqual(expectations["recesses"][-1]["shape"], "loft_z")
        self.assertEqual(len(expectations["recesses"][-1]["sections"]), 2)
        invalid = copy.deepcopy(job)
        invalid["validation"]["recesses"][-1]["sections"][1]["z"] = -1.0
        with self.assertRaises(SchemaError):
            load_expectations(invalid)


class AssemblyGeometryTests(unittest.TestCase):
    def test_axis_gap_and_connected_components(self):
        first = {"min": [0.0, 0.0, 0.0], "max": [1.0, 1.0, 1.0]}
        touching = {"min": [1.0, 0.2, 0.2], "max": [2.0, 0.8, 0.8]}
        separate = {"min": [1.25, 0.2, 0.2], "max": [2.0, 0.8, 0.8]}
        self.assertEqual(assembly_audit.axis_gap(first, touching), 0.0)
        self.assertAlmostEqual(assembly_audit.axis_gap(first, separate), 0.25)
        self.assertEqual(assembly_audit.connected_components(4, [(0, 1), (1, 2)]), [[0, 1, 2], [3]])

    def test_duplicate_groups_use_geometry_signature_not_names(self):
        parts = [
            {"name": "A", "signature": "same"},
            {"name": "B", "signature": "same"},
            {"name": "C", "signature": "different"},
        ]
        self.assertEqual(assembly_audit.duplicate_groups(parts), [["A", "B"]])

    def test_mesh_signature_ignores_vertex_and_triangle_order(self):
        vertices = [(0, 0, 0), (1, 0, 0), (1, 1, 0), (0, 1, 0)]
        triangles = [(0, 1, 2), (0, 2, 3)]
        reordered_vertices = [vertices[index] for index in (2, 0, 3, 1)]
        reordered_triangles = [(1, 3, 0), (0, 2, 1)]
        self.assertEqual(
            assembly_audit.mesh_signature(vertices, triangles),
            assembly_audit.mesh_signature(reordered_vertices, reordered_triangles),
        )
        changed = list(vertices)
        changed[1] = (1.1, 0, 0)
        self.assertNotEqual(
            assembly_audit.mesh_signature(vertices, triangles),
            assembly_audit.mesh_signature(changed, triangles),
        )

    def test_semantic_zones_reject_rear_bow_and_forward_stern_parts(self):
        base = {"min": [-2.0, -2.0, -20.0], "max": [2.0, 2.0, 20.0]}
        parts = [
            {"name": "LOD0__KX_BOW_RAM__Ram", "min": [-1, -1, 8], "max": [1, 1, 12]},
            {"name": "LOD0__KX_ENGINE_RING__Ring", "min": [-1, -1, -12], "max": [1, 1, -8], "placement_zone": "rear"},
            {"name": "LOD0__KX_BOW_SPEAR__Spear", "min": [-1, -1, -20], "max": [1, 1, -12]},
            {"name": "LOD0__KX_ENGINE_RING__Ring", "min": [-1, -1, 12], "max": [1, 1, 20], "placement_zone": "rear"},
        ]
        errors = assembly_audit.semantic_errors(parts, base)
        self.assertEqual([item["name"] for item in errors], [
            "LOD0__KX_BOW_RAM__Ram", "LOD0__KX_ENGINE_RING__Ring",
        ])
        self.assertEqual([item["declared_zone"] for item in errors], ["forward", "rear"])

    def test_report_status_is_recomputed_and_build_reopen_fingerprint_is_stable(self):
        lod = {
            "visible_parts": 2,
            "non_manifold_meshes": [],
            "duplicate_groups": [],
            "connected_component_count": 1,
            "disconnected_components": [],
            "semantic_errors": [],
        }
        report = {
            "asset_id": "ship.test",
            "category": "ship",
            "status": "passed",
            "errors": [],
            "lods": {name: dict(lod) for name in ("LOD0", "LOD1", "LOD2")},
        }
        self.assertEqual(assembly_audit.evaluate_assembly_report(report), [])
        self.assertEqual(assembly_audit.assembly_fingerprint(report), assembly_audit.assembly_fingerprint(copy.deepcopy(report)))
        report["lods"]["LOD0"]["non_manifold_meshes"] = [{"name": "open", "non_manifold_edges": 4}]
        errors = assembly_audit.evaluate_assembly_report(report)
        self.assertIn("LOD0:open_or_non_manifold:open:4", errors)
        self.assertIn("report_error_list_mismatch", errors)
        self.assertTrue(any(error.startswith("report_status_mismatch") for error in errors))


if __name__ == "__main__":
    unittest.main(verbosity=2)
