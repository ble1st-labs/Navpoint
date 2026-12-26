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
EXAMPLE_DIR = SCRIPT_DIR / "schema_examples"


def read_json(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def reference_job(filename: str) -> dict:
    return read_json(REFERENCE_DIR / filename)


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
        jobs = [reference_job(name) for name in (
            "ship_m2_standard.json", "turret_pulse_s.json",
            "turret_pulse_m.json", "turret_pulse_l.json",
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
        standard_job = reference_job("ship_m2_standard.json")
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
        standard = reference_job("ship_m2_standard.json")
        standard["validation"]["hardpoint_rules"].pop()
        with self.assertRaises(SchemaError):
            load_expectations(standard)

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


if __name__ == "__main__":
    unittest.main(verbosity=2)
