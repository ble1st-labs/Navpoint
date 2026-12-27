#!/usr/bin/env python3
"""Standard-library tests for job-driven schemas and generic anchor validation."""
from __future__ import annotations

import copy
import json
import subprocess
import sys
import unittest
from unittest import mock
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
MINING_DIR = SCRIPT_DIR / "jobs" / "mining_capsule"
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

    def test_mining_ship_uses_exact_miner_simulation_hardpoints(self):
        job = read_json(MINING_DIR / "ship_concept_11_schuerfer.json")
        expectations = load_expectations(job)
        self.assertEqual(expectations["hardpoint_mode"], "simulation")
        definitions = load_hardpoints(
            job["simulation"]["path"], job["simulation"]["hardpoints_symbol"]
        )
        self.assertEqual(job["simulation"]["hardpoints_symbol"], "MINER_HARDPOINTS")
        self.assertEqual(
            [item["id"] for item in expectations["hardpoints"]],
            [item["id"] for item in definitions],
        )
        for actual, expected in zip(expectations["hardpoints"], definitions):
            self.assertEqual(actual["transform_source"], "simulation_definition")
            self.assertEqual(actual["local_position"], expected["local_position"])
            self.assertEqual(actual["local_direction"], expected["local_direction"])
            self.assertEqual(actual["simulation_definition"], expected["simulation_definition"])

    def test_mining_builder_rules_are_matched_by_id_not_zip_position(self):
        job = read_json(MINING_DIR / "ship_concept_11_schuerfer.json")
        definitions = load_hardpoints(
            job["simulation"]["path"], job["simulation"]["hardpoints_symbol"]
        )
        expectations = load_expectations(job)
        self.assertEqual(
            [rule["debug"]["label"] for rule in expectations["hardpoints"]],
            ["T0", "U0", "U1", "U2"],
        )
        swapped = copy.deepcopy(job)
        rules = swapped["validation"]["hardpoint_rules"]
        rules[1]["debug"]["label"], rules[2]["debug"]["label"] = rules[2]["debug"]["label"], rules[1]["debug"]["label"]
        swapped_expectations = load_expectations(swapped)
        self.assertEqual(
            [rule["debug"]["label"] for rule in swapped_expectations["hardpoints"]],
            ["T0", "U1", "U0", "U2"],
        )
        reordered = copy.deepcopy(job)
        reordered["validation"]["hardpoint_rules"].reverse()
        with self.assertRaises(SchemaError):
            load_expectations(reordered)
        missing = copy.deepcopy(job)
        missing["validation"]["hardpoint_rules"].pop()
        with self.assertRaises(SchemaError):
            load_expectations(missing)

    def test_concept_weapon_jobs_do_not_claim_implemented_simulation_ids(self):
        weapons_dir = SCRIPT_DIR / "jobs" / "weapons"
        for filename in ("weapon_fixed_pulse_1_m.json", "weapon_fixed_pulse_1_l.json"):
            with self.subTest(filename=filename):
                job = read_json(weapons_dir / filename)
                self.assertEqual(job["status"], "graybox")
                self.assertEqual(job["simulation_refs"], [])
                self.assertIn("without its own simulation weapon/module definition", job["simulation_note"])

    def test_weapon_notes_match_declared_muzzle_counts(self):
        expected = {
            "weapon_fixed_pulse_1_m.json": ("single-channel", 1),
            "weapon_fixed_pulse_1_l.json": ("single-rail", 1),
            "weapon_defense_pulse_1_l.json": ("twin-emitter", 2),
            "weapon_heavy_fixed_cannon_1_m.json": ("single-barrel", 1),
            "weapon_heavy_fixed_cannon_1_l.json": ("single-barrel", 1),
            "weapon_point_defense_1_s.json": ("single-emitter", 1),
            "weapon_point_defense_1_m.json": ("single-barrel", 1),
            "weapon_point_defense_1_l.json": ("twin-emitter", 2),
        }
        for filename, (description, count) in expected.items():
            with self.subTest(filename=filename):
                job = read_json(SCRIPT_DIR / "jobs" / "weapons" / filename)
                self.assertEqual(len(job["validation"]["muzzles"]), count)
                self.assertIn(description, job["design_notes"][0])

    def test_scout_simulation_hardpoints_include_exact_firing_arcs(self):
        job = read_json(SCRIPT_DIR / "jobs" / "scout_capsule" / "ship_m2_scout.json")
        definitions = load_hardpoints(
            job["simulation"]["path"], job["simulation"]["hardpoints_symbol"]
        )
        for definition in definitions:
            merged, _ = merge_hardpoint_definition(job, definition)
            self.assertEqual(merged["firing_arc"], definition["firing_arc"])
        self.assertEqual(definitions[0]["firing_arc"]["yaw_half_angle"], 0.08)
        self.assertEqual(definitions[0]["firing_arc"]["pitch_half_angle"], 0.08)

    def test_manifest_validation_rejects_stale_simulation_firing_arc(self):
        job = read_json(SCRIPT_DIR / "jobs" / "scout_capsule" / "ship_m2_scout.json")
        expectations = load_expectations(job)
        definitions = load_hardpoints(
            job["simulation"]["path"], job["simulation"]["hardpoints_symbol"]
        )
        asset = {
            "asset_id": "ship.m2.scout",
            "hardpoints": [merge_hardpoint_definition(job, item)[0] for item in definitions],
            "mounts": [], "pivots": [], "muzzles": [],
            "anchors": [
                {key: copy.deepcopy(value) for key, value in item.items() if key != "properties"}
                | copy.deepcopy(item["properties"])
                for item in expectations["anchors"]
            ],
        }
        checks = asset_validator.Checks()
        asset_validator.validate_manifest_anchors(asset, expectations, checks)
        self.assertEqual(checks.errors, [])
        asset["hardpoints"][0]["firing_arc"]["yaw_half_angle"] = 0.22
        checks = asset_validator.Checks()
        asset_validator.validate_manifest_anchors(asset, expectations, checks)
        self.assertIn(
            "ship.m2.scout/scout_fixed_forward/manifest: exact firing_arc",
            checks.errors,
        )
        asset["hardpoints"][0]["firing_arc"] = None
        checks = asset_validator.Checks()
        asset_validator.validate_manifest_anchors(asset, expectations, checks)
        self.assertIn(
            "ship.m2.scout/scout_fixed_forward/manifest: exact firing_arc",
            checks.errors,
        )
        asset["hardpoints"][0]["firing_arc"] = copy.deepcopy(expectations["hardpoints"][0]["firing_arc"])
        asset["hardpoints"][0]["firing_arc"]["undeclared"] = 1.0
        checks = asset_validator.Checks()
        asset_validator.validate_manifest_anchors(asset, expectations, checks)
        self.assertIn(
            "ship.m2.scout/scout_fixed_forward/manifest: exact firing_arc",
            checks.errors,
        )

    def test_glb_validation_requires_exact_simulation_firing_arc(self):
        job = read_json(SCRIPT_DIR / "jobs" / "scout_capsule" / "ship_m2_scout.json")
        for rule in job["validation"]["hardpoint_rules"]:
            if "firing_arc" not in rule["required_extras"]:
                rule["required_extras"].append("firing_arc")
        expectations = load_expectations(job)
        definitions = load_hardpoints(
            job["simulation"]["path"], job["simulation"]["hardpoints_symbol"]
        )
        merged = [merge_hardpoint_definition(job, item)[0] for item in definitions]
        nodes = [root_node(job["asset_id"])]
        parents = {}
        for item in merged:
            index = len(nodes)
            nodes.append({
                "name": item["id"],
                "translation": item["local_position"],
                "rotation": item["local_rotation_quaternion_xyzw"],
                "extras": {
                    key: copy.deepcopy(value) for key, value in item.items()
                    if key not in {"id", "local_position", "local_rotation_quaternion_xyzw", "socket", "debug", "physical_socket_required"}
                } | {"navpoint_role": "hardpoint"},
            })
            parents[index] = 0
        for item in expectations["anchors"]:
            index = len(nodes)
            nodes.append({
                "name": item["id"],
                "translation": item["local_position"],
                "rotation": item["local_rotation_quaternion_xyzw"],
                "extras": {
                    "navpoint_role": "anchor",
                    **item["properties"],
                    **({"local_direction": item["local_direction"]} if "local_direction" in item else {}),
                },
            })
            parents[index] = 0
        for index in range(1, len(merged) + 1):
            nodes[index]["extras"]["hardpoint_id"] = nodes[index]["name"]

        def analysis():
            result = fake_analysis(nodes, parents)
            result.mesh_reports = [
                {"node": index, "role": "visible"}
                for index in range(1, len(merged) + 1)
            ]
            return result

        checks = asset_validator.Checks()
        asset_validator.validate_glb_anchors(
            {"asset_id": job["asset_id"]}, expectations,
            {"LOD0": analysis()}, checks,
        )
        self.assertEqual(checks.errors, [])
        nodes[1]["extras"]["firing_arc"]["yaw_half_angle"] = 0.22
        checks = asset_validator.Checks()
        asset_validator.validate_glb_anchors(
            {"asset_id": job["asset_id"]}, expectations,
            {"LOD0": analysis()}, checks,
        )
        self.assertTrue(any("required GLB extra firing_arc" in error for error in checks.errors))
        nodes[1]["extras"]["firing_arc"]["yaw_half_angle"] = 0.08
        nodes[1]["extras"]["firing_arc"]["undeclared"] = 1.0
        checks = asset_validator.Checks()
        asset_validator.validate_glb_anchors(
            {"asset_id": job["asset_id"]}, expectations,
            {"LOD0": analysis()}, checks,
        )
        self.assertTrue(any("required GLB extra firing_arc" in error for error in checks.errors))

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

    def test_git_scope_allows_game_catalog_changes_but_rejects_simulation_changes(self):
        simulation = "crates/simulation/src/definitions.rs"
        simulation_directory = "crates/simulation"
        simulation_prefix_lookalike = "crates/simulation_extra/src/definitions.rs"
        game_catalog = "crates/game/src/model_catalog/data.rs"
        game_test = "crates/game/tests/model_catalog.rs"
        self.assertTrue(asset_validator.is_protected_simulation_path(simulation))
        self.assertTrue(asset_validator.is_protected_simulation_path(simulation_directory))
        self.assertFalse(asset_validator.is_protected_simulation_path(simulation_prefix_lookalike))
        self.assertFalse(asset_validator.is_protected_simulation_path(game_catalog))
        self.assertFalse(asset_validator.is_protected_simulation_path(game_test))
        self.assertFalse(asset_validator.is_protected_simulation_path("assets/runtime/mining_capsule/ship.concept.11.schuerfer.lod0.glb"))

    def test_validate_git_rejects_simulation_change_and_accepts_game_catalog_change(self):
        def run_validate_git(changed_path, raw_status=False):
            def run(command, **kwargs):
                if command[:3] == ["git", "branch", "--show-current"]:
                    return subprocess.CompletedProcess(command, 0, stdout="fix/schuerfer-hardpoints\n", stderr="")
                if command[:2] == ["git", "diff"]:
                    return subprocess.CompletedProcess(command, 0, stdout="", stderr="")
                if command[:2] == ["git", "status"]:
                    status = changed_path if raw_status else f" M {changed_path}\0"
                    return subprocess.CompletedProcess(command, 0, stdout=status, stderr="")
                raise AssertionError(command)

            checks = asset_validator.Checks()
            with mock.patch.object(asset_validator.subprocess, "run", side_effect=run), \
                    mock.patch.object(asset_validator.os, "walk", return_value=[]):
                asset_validator.validate_git(checks)
            return checks

        accepted = run_validate_git("crates/game/src/model_catalog/data.rs")
        self.assertNotIn("git: no simulation crate changes", accepted.errors)
        rejected = run_validate_git("crates/simulation/src/definitions.rs")
        self.assertIn("git: no simulation crate changes", rejected.errors)
        renamed = run_validate_git("R  crates/game/src/old.rs\0crates/simulation/src/definitions.rs\0", raw_status=True)
        self.assertIn("git: no simulation crate changes", renamed.errors)
        copied = run_validate_git("C  crates/game/src/old.rs\0crates/simulation/src/definitions.rs\0", raw_status=True)
        self.assertIn("git: no simulation crate changes", copied.errors)
        renamed_out = run_validate_git("R  crates/simulation/src/definitions.rs\0crates/game/src/definitions.rs\0", raw_status=True)
        self.assertIn("git: no simulation crate changes", renamed_out.errors)

    def test_source_audit_lists_asset_root_only_once(self):
        asset = read_json(
            SCRIPT_DIR.parent.parent / "assets/manifest.d/mining_capsule/ship.concept.11.schuerfer.asset.json"
        )
        frames = asset["source_editability"]["frames"]
        roots = [frame for frame in frames if frame["role"] == "asset_root"]
        self.assertEqual(roots, [{"name": "ASSET__ship.concept.11.schuerfer", "role": "asset_root"}])
        self.assertEqual(len(frames), len({(frame["name"], frame["role"]) for frame in frames}))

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

    def test_verification_file_references_reject_missing_reports(self):
        existing = "assets/manifest.d/scout_capsule/reproducibility-review-2026-12-26.json"
        missing = "assets/manifest.d/scout_capsule/definitely-missing-reproducibility.json"
        checks = asset_validator.Checks()
        asset_validator.validate_verification_file_references(
            {"verification_files": {"historical": [existing], "current": missing}}, checks, "test",
        )
        self.assertTrue(any("reference existing reports only" in error for error in checks.errors))
        checks = asset_validator.Checks()
        asset_validator.validate_verification_file_references(
            {"verification_files": {"historical": [existing]}}, checks, "test",
        )
        self.assertEqual(checks.errors, [])

    def test_reproducibility_scope_checks_group_and_current_inputs(self):
        asset = {
            "asset_id": "ship.test",
            "outputs": [{"path": "assets/runtime/group/ship.test.lod0.glb", "sha256": "glb-a"}],
            "previews": [{"path": "assets/previews/group/ship.test.png", "sha256": "png-a"}],
        }
        capsule = {
            "asset_id": "utility.test",
            "outputs": [{"path": "assets/runtime/group/utility.test.lod0.glb", "sha256": "capsule-glb"}],
            "previews": [{"path": "assets/previews/group/utility.test.png", "sha256": "capsule-png"}],
        }
        runtime = {item["path"] for item in asset["outputs"] + capsule["outputs"]}
        previews = {item["path"] for item in asset["previews"] + capsule["previews"]}
        report = {
            "status": "passed",
            "comparison": "A/B",
            "test_asset": "ship.test",
            "generator_input_count": 0,
            "generator_inputs_bit_identical_a_c": True,
            "generator_input_sha256_a_c": {},
            "runtime_glb_sha256_a_c": {
                asset["outputs"][0]["path"]: {"bit_identical": True, "sha256_a": "glb-a", "sha256_b": "glb-a"},
            },
            "group_runtime_glb_sha256_a_c": {
                item["path"]: {"bit_identical": True, "sha256_a": item["sha256"], "sha256_b": item["sha256"]}
                for item in asset["outputs"] + capsule["outputs"]
            },
            "preview_test": {
                "ship_normalized_preview_sha256_a_c": {
                    asset["previews"][0]["path"]: {"bit_identical": True, "sha256_a": "png-a", "sha256_b": "png-a"},
                },
                "group_normalized_preview_sha256_a_c": {
                    item["path"]: {"bit_identical": True, "sha256_a": item["sha256"], "sha256_b": item["sha256"]}
                    for item in asset["previews"] + capsule["previews"]
                },
            },
        }
        checks = asset_validator.Checks()
        asset_validator.validate_reproducibility_scope(report, [asset, capsule], runtime, previews, checks)
        self.assertIn("reproducibility: explicit non-empty identical build-input scope", checks.errors)
        self.assertFalse(any("exact group" in error for error in checks.errors))
        del report["group_runtime_glb_sha256_a_c"][capsule["outputs"][0]["path"]]
        checks = asset_validator.Checks()
        asset_validator.validate_reproducibility_scope(report, [asset, capsule], runtime, previews, checks)
        self.assertIn("reproducibility: exact group runtime scope", checks.errors)
        report["status"] = "superseded"
        checks = asset_validator.Checks()
        asset_validator.validate_reproducibility_scope(report, [asset, capsule], runtime, previews, checks)
        self.assertIn("reproducibility: historical/non-passed evidence is not current passed proof", checks.warnings)
        self.assertNotIn("reproducibility: historical/non-passed evidence is not current passed proof", checks.errors)

    def test_reproducibility_scope_requires_maps_and_supports_a_c(self):
        asset = {
            "asset_id": "ship.test",
            "outputs": [{"path": "assets/runtime/group/ship.test.lod0.glb", "sha256": "glb-a"}],
            "previews": [{"path": "assets/previews/group/ship.test.png", "sha256": "png-a"}],
        }
        runtime = {asset["outputs"][0]["path"]}
        previews = {asset["previews"][0]["path"]}
        report = {
            "status": "passed",
            "comparison": "A/C",
            "test_asset": "ship.test",
            "generator_input_count": 0,
            "generator_inputs_bit_identical_a_c": True,
            "generator_input_sha256_a_c": {},
        }
        checks = asset_validator.Checks()
        asset_validator.validate_reproducibility_scope(report, [asset], runtime, previews, checks)
        for label in ("group runtime map required", "group preview map required", "test-asset runtime map required", "test-asset preview map required"):
            self.assertIn(f"reproducibility: {label}", checks.errors)
        report["runtime_glb_sha256_a_c"] = {
            asset["outputs"][0]["path"]: {"bit_identical": True, "sha256_a": "glb-a", "sha256_c": "glb-a"},
        }
        report["group_runtime_glb_sha256_a_c"] = copy.deepcopy(report["runtime_glb_sha256_a_c"])
        ship_previews = {
            asset["previews"][0]["path"]: {"bit_identical": True, "sha256_a": "png-a", "sha256_c": "png-a"},
        }
        report["preview_test"] = {
            "ship_normalized_preview_sha256_a_c": ship_previews,
            "group_normalized_preview_sha256_a_c": copy.deepcopy(ship_previews),
        }
        checks = asset_validator.Checks()
        asset_validator.validate_reproducibility_scope(report, [asset], runtime, previews, checks)
        self.assertFalse(any("current hash" in error for error in checks.errors), checks.errors)
        report["group_runtime_glb_sha256_a_c"][asset["outputs"][0]["path"]]["sha256_c"] = "wrong"
        checks = asset_validator.Checks()
        asset_validator.validate_reproducibility_scope(report, [asset], runtime, previews, checks)
        self.assertTrue(any("A/C/current hash" in error for error in checks.errors))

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
