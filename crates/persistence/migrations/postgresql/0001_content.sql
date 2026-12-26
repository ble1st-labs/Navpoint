-- PostgreSQL counterpart of the versioned SQLite baseline.
-- BYTEA stores the same versioned four-byte f32 representation.
CREATE TABLE persistence_migrations (
    version INTEGER PRIMARY KEY,
    migration_id TEXT NOT NULL UNIQUE,
    schema_hash TEXT NOT NULL
);
CREATE TABLE persistence_table_status (
    table_name TEXT PRIMARY KEY,
    implementation_status TEXT NOT NULL,
    evidence TEXT NOT NULL
);

-- Implemented M2 content.  One content SQLite file pins exactly one package
-- version; runtime floats are four-byte little-endian f32 BYTEAs.
CREATE TABLE resources (
    resource_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    name TEXT NOT NULL,
    unit_volume BYTEA NOT NULL,
    unit_mass BYTEA NOT NULL,
    mass_factor BYTEA NOT NULL,
    category TEXT,
    base_price BYTEA,
    legal_class TEXT
);
CREATE TABLE module_definitions (
    module_definition_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    module_type TEXT NOT NULL,
    module_size TEXT NOT NULL,
    mass BYTEA NOT NULL,
    hull_max BYTEA NOT NULL,
    energy_demand BYTEA NOT NULL,
    energy_production BYTEA NOT NULL,
    capacitor_capacity BYTEA NOT NULL,
    cargo_volume_capacity BYTEA NOT NULL,
    cargo_mass_capacity BYTEA NOT NULL,
    priority INTEGER NOT NULL,
    definition_order INTEGER NOT NULL,
    compatible_mounts BYTEA NOT NULL,
    default_active INTEGER NOT NULL,
    docked_only INTEGER NOT NULL,
    requires_energy INTEGER NOT NULL,
    weapon_id TEXT
);
CREATE TABLE weapon_definitions (
    weapon_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    charge_time_seconds BYTEA NOT NULL,
    cooldown_seconds BYTEA NOT NULL,
    ammo_capacity INTEGER NOT NULL,
    damage BYTEA NOT NULL,
    rotating INTEGER NOT NULL,
    charge_energy BYTEA NOT NULL,
    shot_energy BYTEA NOT NULL
);
CREATE TABLE flight_profiles (
    flight_profile_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    acceleration BYTEA NOT NULL,
    max_speed BYTEA NOT NULL,
    brake_deceleration BYTEA NOT NULL,
    brake_input_deceleration BYTEA NOT NULL,
    turn_speed BYTEA NOT NULL,
    pitch_speed BYTEA NOT NULL,
    max_pitch BYTEA NOT NULL
);
CREATE TABLE engine_profiles (
    engine_profile_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    idle_demand BYTEA NOT NULL,
    thrust_demand BYTEA NOT NULL,
    maneuver_demand BYTEA NOT NULL
);
CREATE TABLE ship_classes (
    ship_class_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    name TEXT NOT NULL,
    hull_max BYTEA NOT NULL,
    mass_dry BYTEA NOT NULL,
    reference_mass BYTEA NOT NULL,
    cargo_volume BYTEA NOT NULL,
    cargo_mass BYTEA NOT NULL,
    energy_capacity BYTEA NOT NULL,
    energy_production BYTEA NOT NULL,
    flight_profile_id TEXT NOT NULL REFERENCES flight_profiles(flight_profile_id),
    engine_profile_id TEXT NOT NULL REFERENCES engine_profiles(engine_profile_id)
);
CREATE TABLE ship_variants (
    ship_variant_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    ship_class_id TEXT NOT NULL REFERENCES ship_classes(ship_class_id),
    role TEXT,
    special_functions BYTEA,
    numeric_budget BYTEA
);
CREATE TABLE slots (
    slot_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    owner_kind TEXT NOT NULL,
    owner_id TEXT NOT NULL,
    slot_kind TEXT NOT NULL,
    slot_ordinal INTEGER NOT NULL,
    position_x BYTEA,
    position_y BYTEA,
    position_z BYTEA,
    direction_x BYTEA,
    direction_y BYTEA,
    direction_z BYTEA,
    hardpoint_type TEXT,
    min_range BYTEA,
    max_range BYTEA,
    yaw_half_angle BYTEA,
    pitch_half_angle BYTEA,
    rotation_speed BYTEA,
    aim_tolerance BYTEA,
    definition_weapon_id TEXT REFERENCES weapon_definitions(weapon_id),
    UNIQUE(owner_kind, owner_id, slot_kind, slot_ordinal)
);
CREATE TABLE slot_compatibility (
    compatibility_rule_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    slot_id TEXT NOT NULL REFERENCES slots(slot_id),
    accepted_types BYTEA NOT NULL,
    accepted_sizes BYTEA NOT NULL,
    accepted_weapon_ids BYTEA NOT NULL,
    accepted_mounts BYTEA NOT NULL,
    rest_rule TEXT NOT NULL
);
CREATE TABLE default_loadouts (
    loadout_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    ship_class_id TEXT NOT NULL REFERENCES ship_classes(ship_class_id),
    ship_variant_id TEXT REFERENCES ship_variants(ship_variant_id),
    configuration_name TEXT,
    definition_order INTEGER NOT NULL
);
CREATE TABLE default_loadout_entries (
    loadout_entry_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    loadout_id TEXT NOT NULL REFERENCES default_loadouts(loadout_id),
    module_definition_id TEXT NOT NULL REFERENCES module_definitions(module_definition_id),
    slot_id TEXT NOT NULL REFERENCES slots(slot_id),
    slot_kind TEXT NOT NULL,
    slot_ordinal INTEGER NOT NULL,
    active INTEGER NOT NULL,
    definition_order INTEGER NOT NULL,
    UNIQUE(loadout_id, definition_order)
);
CREATE TABLE recipes (
    recipe_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    recipe_version INTEGER NOT NULL,
    duration_seconds BYTEA NOT NULL,
    energy_per_second BYTEA NOT NULL,
    station_role_id TEXT,
    production_line TEXT
);
CREATE TABLE recipe_stacks (
    recipe_stack_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    recipe_id TEXT NOT NULL REFERENCES recipes(recipe_id),
    resource_id TEXT NOT NULL REFERENCES resources(resource_id),
    direction TEXT NOT NULL,
    quantity BYTEA NOT NULL,
    stack_ordinal INTEGER NOT NULL,
    UNIQUE(recipe_id, direction, stack_ordinal)
);

-- Documented future content tables.  They are migrated but intentionally empty.
CREATE TABLE deposit_types (
    deposit_type_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    resource_id TEXT NOT NULL REFERENCES resources(resource_id),
    source_kind TEXT NOT NULL,
    capacity BYTEA,
    depletion_rule BYTEA,
    respawn_rule BYTEA,
    yield_profile BYTEA
);
CREATE TABLE mining_module_yields (
    mining_yield_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    module_definition_id TEXT REFERENCES module_definitions(module_definition_id),
    weapon_id TEXT REFERENCES weapon_definitions(weapon_id),
    deposit_type_id TEXT NOT NULL REFERENCES deposit_types(deposit_type_id),
    nominal_rate BYTEA,
    energy_scaling BYTEA,
    deposit_multiplier BYTEA,
    CHECK ((module_definition_id IS NULL) <> (weapon_id IS NULL))
);
CREATE TABLE station_type_definitions (
    station_type_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    role_number INTEGER NOT NULL UNIQUE,
    civil_function TEXT,
    military_function TEXT,
    passenger_service INTEGER,
    responsibility TEXT
);
CREATE TABLE faction_definitions (
    faction_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    instance_scope TEXT NOT NULL,
    name TEXT,
    starting_values BYTEA,
    hq_reference TEXT
);
CREATE TABLE gate_class_definitions (
    gate_class_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    mass_limit BYTEA,
    speed_limit BYTEA,
    charge_time BYTEA,
    energy_requirement BYTEA,
    capacity INTEGER,
    cooldown BYTEA
);
CREATE TABLE gate_link_types (
    gate_link_type_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    base_transit_seconds BYTEA,
    route_flags BYTEA
);
CREATE TABLE gate_link_type_compatibility (
    gate_link_type_id TEXT NOT NULL REFERENCES gate_link_types(gate_link_type_id),
    gate_class_id TEXT NOT NULL REFERENCES gate_class_definitions(gate_class_id),
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    class_limits BYTEA,
    PRIMARY KEY(gate_link_type_id, gate_class_id)
);
CREATE TABLE formation_definitions (
    formation_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    formation_type TEXT NOT NULL,
    ordered_offsets BYTEA NOT NULL
);
CREATE TABLE research_definitions (
    research_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    costs BYTEA,
    duration_seconds BYTEA,
    unlocks BYTEA
);
CREATE TABLE research_links (
    research_link_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    source_research_id TEXT REFERENCES research_definitions(research_id),
    target_research_id TEXT REFERENCES research_definitions(research_id),
    target_content_id TEXT,
    link_type TEXT NOT NULL
);

CREATE TABLE content_package_manifest (
    content_package_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_id TEXT NOT NULL,
    content_hash TEXT NOT NULL,
    schema_scope TEXT NOT NULL,
    implementation_status TEXT NOT NULL,
    activation_status TEXT NOT NULL,
    seed_uri TEXT NOT NULL,
    PRIMARY KEY(content_package_id, content_version)
);
CREATE UNIQUE INDEX content_package_one_active
    ON content_package_manifest(activation_status)
    WHERE activation_status = 'active';
