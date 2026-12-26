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
-- version; runtime floats are four-byte little-endian f32 BLOBs.
CREATE TABLE resources (
    resource_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    name TEXT NOT NULL,
    unit_volume BLOB NOT NULL,
    unit_mass BLOB NOT NULL,
    mass_factor BLOB NOT NULL,
    category TEXT,
    base_price BLOB,
    legal_class TEXT
);
CREATE TABLE module_definitions (
    module_definition_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    module_type TEXT NOT NULL,
    module_size TEXT NOT NULL,
    mass BLOB NOT NULL,
    hull_max BLOB NOT NULL,
    energy_demand BLOB NOT NULL,
    energy_production BLOB NOT NULL,
    capacitor_capacity BLOB NOT NULL,
    cargo_volume_capacity BLOB NOT NULL,
    cargo_mass_capacity BLOB NOT NULL,
    priority INTEGER NOT NULL,
    definition_order INTEGER NOT NULL,
    compatible_mounts BLOB NOT NULL,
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
    charge_time_seconds BLOB NOT NULL,
    cooldown_seconds BLOB NOT NULL,
    ammo_capacity INTEGER NOT NULL,
    damage BLOB NOT NULL,
    rotating INTEGER NOT NULL,
    charge_energy BLOB NOT NULL,
    shot_energy BLOB NOT NULL
);
CREATE TABLE flight_profiles (
    flight_profile_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    acceleration BLOB NOT NULL,
    max_speed BLOB NOT NULL,
    brake_deceleration BLOB NOT NULL,
    brake_input_deceleration BLOB NOT NULL,
    turn_speed BLOB NOT NULL,
    pitch_speed BLOB NOT NULL,
    max_pitch BLOB NOT NULL
);
CREATE TABLE engine_profiles (
    engine_profile_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    idle_demand BLOB NOT NULL,
    thrust_demand BLOB NOT NULL,
    maneuver_demand BLOB NOT NULL
);
CREATE TABLE ship_classes (
    ship_class_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    name TEXT NOT NULL,
    hull_max BLOB NOT NULL,
    mass_dry BLOB NOT NULL,
    reference_mass BLOB NOT NULL,
    cargo_volume BLOB NOT NULL,
    cargo_mass BLOB NOT NULL,
    energy_capacity BLOB NOT NULL,
    energy_production BLOB NOT NULL,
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
    special_functions BLOB,
    numeric_budget BLOB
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
    position_x BLOB,
    position_y BLOB,
    position_z BLOB,
    direction_x BLOB,
    direction_y BLOB,
    direction_z BLOB,
    hardpoint_type TEXT,
    min_range BLOB,
    max_range BLOB,
    yaw_half_angle BLOB,
    pitch_half_angle BLOB,
    rotation_speed BLOB,
    aim_tolerance BLOB,
    definition_weapon_id TEXT REFERENCES weapon_definitions(weapon_id),
    UNIQUE(owner_kind, owner_id, slot_kind, slot_ordinal)
);
CREATE TABLE slot_compatibility (
    compatibility_rule_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    slot_id TEXT NOT NULL REFERENCES slots(slot_id),
    accepted_types BLOB NOT NULL,
    accepted_sizes BLOB NOT NULL,
    accepted_weapon_ids BLOB NOT NULL,
    accepted_mounts BLOB NOT NULL,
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
    duration_seconds BLOB NOT NULL,
    energy_per_second BLOB NOT NULL,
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
    quantity BLOB NOT NULL,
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
    capacity BLOB,
    depletion_rule BLOB,
    respawn_rule BLOB,
    yield_profile BLOB
);
CREATE TABLE mining_module_yields (
    mining_yield_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    module_definition_id TEXT REFERENCES module_definitions(module_definition_id),
    weapon_id TEXT REFERENCES weapon_definitions(weapon_id),
    deposit_type_id TEXT NOT NULL REFERENCES deposit_types(deposit_type_id),
    nominal_rate BLOB,
    energy_scaling BLOB,
    deposit_multiplier BLOB,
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
    starting_values BLOB,
    hq_reference TEXT
);
CREATE TABLE gate_class_definitions (
    gate_class_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    mass_limit BLOB,
    speed_limit BLOB,
    charge_time BLOB,
    energy_requirement BLOB,
    capacity INTEGER,
    cooldown BLOB
);
CREATE TABLE gate_link_types (
    gate_link_type_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    base_transit_seconds BLOB,
    route_flags BLOB
);
CREATE TABLE gate_link_type_compatibility (
    gate_link_type_id TEXT NOT NULL REFERENCES gate_link_types(gate_link_type_id),
    gate_class_id TEXT NOT NULL REFERENCES gate_class_definitions(gate_class_id),
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    class_limits BLOB,
    PRIMARY KEY(gate_link_type_id, gate_class_id)
);
CREATE TABLE formation_definitions (
    formation_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    formation_type TEXT NOT NULL,
    ordered_offsets BLOB NOT NULL
);
CREATE TABLE research_definitions (
    research_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    costs BLOB,
    duration_seconds BLOB,
    unlocks BLOB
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
