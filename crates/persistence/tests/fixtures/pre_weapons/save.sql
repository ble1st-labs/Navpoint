PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE persistence_migrations (
    version INTEGER PRIMARY KEY,
    migration_id TEXT NOT NULL UNIQUE,
    schema_hash TEXT NOT NULL
);
INSERT INTO persistence_migrations VALUES(1,'0001_er_foundation','e3959198ef8c8a78485a0501534b676aa279675891ade724b0b64a57eae01bb1');
CREATE TABLE persistence_table_status (
    table_name TEXT PRIMARY KEY,
    implementation_status TEXT NOT NULL,
    evidence TEXT NOT NULL
);
INSERT INTO persistence_table_status VALUES('save_meta','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('schema_migrations','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('legacy_id_mappings','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('rng_streams','foundation_only','Explicit snapshot metadata only; simulation has no RNG source');
INSERT INTO persistence_table_status VALUES('sectors','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('entities','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('ships','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('ship_state','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('control_state','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('npc_motion_state','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('ship_modules','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('station_modules','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('weapon_runtime','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('production_runtime','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('production_reservations','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('pending_outputs','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('deposit_instances','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('mining_runtime','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('cargo_holds','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('cargo_stacks','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('energy_states','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('energy_allocations','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('stations','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('station_hull','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('station_inventories','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('station_trade_offers','unimplemented_empty','Current offers are derived; persistent offers are not implemented');
INSERT INTO persistence_table_status VALUES('credit_accounts','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('trade_transactions','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('trade_ledger_entries','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('command_queue','implemented_m2_runtime','Written and read by the checked M2 ECS snapshot roundtrip');
INSERT INTO persistence_table_status VALUES('persistent_orders','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('order_waypoints','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('fleets','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('fleet_memberships','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('focus_fire_orders','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('reinforcement_requests','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('contracts','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('passengers','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('contract_items','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('faction_reputation','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('faction_research','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('diplomacy_relations','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('diplomacy_events','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('outposts','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('trade_routes','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('trade_route_legs','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('faction_consequences','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('npc_identities','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('npc_lifecycle_events','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('simulation_presences','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('offscreen_states','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('economy_ticks','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('random_events','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('station_complexes','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('station_role_assignments','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('passenger_services','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('sector_hq_policies','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('faction_hq_policies','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('police_jurisdictions','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('defense_assignments','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('fleet_base_assignments','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_endpoints','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_links','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_runtime','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_queue_entries','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_transits','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_transit_bookings','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('customs_rules','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('customs_inspections','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('toll_rules','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('blockades','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_permissions','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('content_package_manifest','implemented_metadata','Pinned package identity and SHA-256; not concept content');
INSERT INTO persistence_table_status VALUES('faction_definitions','future_empty','Documented schema foundation only; no seed or runtime repository');
CREATE TABLE save_meta (
    save_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL,
    shard_id TEXT NOT NULL,
    sector_id TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    content_package_id TEXT NOT NULL,
    seed_version INTEGER NOT NULL,
    tick INTEGER NOT NULL,
    fixed_delta_seconds BLOB NOT NULL,
    game_version TEXT NOT NULL,
    checksum TEXT NOT NULL,
    inactive_sectors_blob BLOB NOT NULL DEFAULT X''
);
INSERT INTO save_meta VALUES('save.pre-weapons','world.local','local','sector.main',1,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','navpoint-m2-sqlite',1,42,X'8988883c','0.1.0','112d86c83931f2b8baf3e510d3b9d63cdce4d501c0de07b3fac28c2f424b9146',X'');
CREATE TABLE sectors (
    sector_id TEXT PRIMARY KEY,
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    world_id TEXT NOT NULL,
    shard_id TEXT NOT NULL,
    numeric_sector_id INTEGER NOT NULL DEFAULT 0,
    game_stock_mode INTEGER NOT NULL DEFAULT 0,
    is_planet_sector INTEGER NOT NULL DEFAULT 0,
    half_extents_x BLOB NOT NULL,
    half_extents_y BLOB NOT NULL,
    half_extents_z BLOB NOT NULL,
    activation_radius BLOB NOT NULL,
    player_acceleration BLOB NOT NULL,
    player_max_speed BLOB NOT NULL,
    player_brake_deceleration BLOB NOT NULL,
    player_brake_input_deceleration BLOB NOT NULL,
    player_turn_speed BLOB NOT NULL,
    player_pitch_speed BLOB NOT NULL,
    player_max_pitch BLOB NOT NULL,
    npc_speed BLOB NOT NULL,
    inactive_motion_scale BLOB NOT NULL,
    undock_offset BLOB NOT NULL
);
INSERT INTO sectors VALUES('sector.main','save.pre-weapons','world.local','local',0,1,1,X'00001644',X'00007a43',X'00001644',X'00007043',X'0000f043',X'0000a043',X'00002043',X'0000f043',X'00002040',X'6666e63f',X'9a99993f',X'0000a842',X'cdcc4c3e',X'00003842');
CREATE TABLE entities (
    entity_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    sector_ordinal INTEGER NOT NULL,
    entity_kind TEXT NOT NULL,
    position_x BLOB NOT NULL,
    position_y BLOB NOT NULL,
    position_z BLOB NOT NULL,
    velocity_x BLOB NOT NULL,
    velocity_y BLOB NOT NULL,
    velocity_z BLOB NOT NULL,
    heading_yaw BLOB NOT NULL,
    heading_pitch BLOB NOT NULL,
    activity TEXT NOT NULL,
    legacy_role TEXT NOT NULL,
    legacy_ordinal INTEGER,
    registry_ship_ordinal INTEGER,
    registry_station_ordinal INTEGER,
    registry_npc_ordinal INTEGER,
    has_player_marker INTEGER NOT NULL,
    UNIQUE(sector_id, sector_ordinal)
);
INSERT INTO entities VALUES('ship.player','sector.main',0,'ship',X'000034c3',X'00000000',X'00000c43',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000','active','player',0,0,NULL,NULL,1);
INSERT INTO entities VALUES('station.alpha','sector.main',1,'station',X'000034c3',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000','active','station',0,NULL,0,NULL,0);
INSERT INTO entities VALUES('station.beta','sector.main',2,'station',X'00005c43',X'0000f042',X'000020c3',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000','active','station',1,NULL,1,NULL,0);
INSERT INTO entities VALUES('station.gamma','sector.main',3,'station',X'000082c3',X'0000c8c2',X'00008cc3',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000','active','station',2,NULL,2,NULL,0);
INSERT INTO entities VALUES('ship.npc.active','sector.main',4,'ship',X'00000000',X'00002042',X'00000c43',X'0000a8c2',X'00000000',X'00000000',X'db0fc93f',X'00000000','active','npc',0,NULL,NULL,0,0);
INSERT INTO entities VALUES('ship.npc.inactive','sector.main',5,'ship',X'0000b443',X'0000a0c2',X'00005cc3',X'00000000',X'00000000',X'00008042',X'db0f49c0',X'00000000','inactive','npc',1,NULL,NULL,1,0);
INSERT INTO entities VALUES('ship.npc.2','sector.main',6,'ship',X'00002042',X'00002041',X'0000be42',X'00000000',X'00000000',X'00000000',X'00000080',X'00000000','active','npc',2,NULL,NULL,2,0);
CREATE TABLE ships (
    ship_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    class_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    faction_id TEXT,
    has_player_marker INTEGER NOT NULL,
    is_player_controlled INTEGER,
    is_sector_player INTEGER,
    control_mode TEXT,
    module_next_instance_id TEXT NOT NULL
);
INSERT INTO ships VALUES('ship.player','sector.main','scout','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',NULL,1,NULL,NULL,NULL,'7');
INSERT INTO ships VALUES('ship.npc.active','sector.main','standard','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',NULL,0,NULL,NULL,NULL,'7');
INSERT INTO ships VALUES('ship.npc.inactive','sector.main','standard','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',NULL,0,NULL,NULL,NULL,'7');
INSERT INTO ships VALUES('ship.npc.2','sector.main','miner','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',NULL,0,NULL,NULL,NULL,'10');
CREATE TABLE ship_state (
    ship_id TEXT PRIMARY KEY REFERENCES ships(ship_id),
    hull BLOB NOT NULL,
    hull_max BLOB NOT NULL,
    mass_dry BLOB NOT NULL,
    reference_mass BLOB NOT NULL,
    module_mass BLOB NOT NULL,
    cargo_mass BLOB NOT NULL,
    total_mass BLOB NOT NULL,
    mass_factor BLOB NOT NULL,
    propulsion_supply_ratio BLOB NOT NULL,
    last_propulsion_demand BLOB NOT NULL
);
INSERT INTO ship_state VALUES('ship.player',X'0080f743',X'0080f743',X'00002f44',X'00007f44',X'0000a043',X'00000080',X'00007f44',X'0000803f',X'0000803f',X'00000000');
INSERT INTO ship_state VALUES('ship.npc.active',X'00803644',X'00803644',X'00007a44',X'0080b144',X'0000d243',X'00000080',X'0080b144',X'0000803f',X'0000803f',X'00000000');
INSERT INTO ship_state VALUES('ship.npc.inactive',X'00803644',X'00803644',X'00007a44',X'0080b144',X'0000d243',X'00000080',X'0080b144',X'0000803f',X'0000803f',X'00000000');
INSERT INTO ship_state VALUES('ship.npc.2',X'00e08344',X'00e08344',X'00009644',X'0000eb44',X'00002a44',X'00000080',X'0000eb44',X'0000803f',X'0000803f',X'00000000');
CREATE TABLE control_state (
    ship_id TEXT PRIMARY KEY REFERENCES ships(ship_id),
    docked_to_entity_id TEXT REFERENCES entities(entity_id),
    legacy_throttle BLOB,
    legacy_turn BLOB,
    legacy_pitch BLOB,
    legacy_dock_requested INTEGER,
    component_throttle BLOB,
    component_turn BLOB,
    component_pitch BLOB,
    component_dock_requested INTEGER,
    CHECK (
        (legacy_throttle IS NULL) = (legacy_turn IS NULL)
        AND (legacy_throttle IS NULL) = (legacy_pitch IS NULL)
        AND (legacy_throttle IS NULL) = (legacy_dock_requested IS NULL)
        AND (component_throttle IS NULL) = (component_turn IS NULL)
        AND (component_throttle IS NULL) = (component_pitch IS NULL)
        AND (component_throttle IS NULL) = (component_dock_requested IS NULL)
    )
);
INSERT INTO control_state VALUES('ship.player',NULL,X'00000000',X'00000000',X'00000000',0,NULL,NULL,NULL,NULL);
CREATE TABLE npc_motion_state (
    ship_id TEXT PRIMARY KEY REFERENCES ships(ship_id),
    waypoint_0_x BLOB NOT NULL,
    waypoint_0_y BLOB NOT NULL,
    waypoint_0_z BLOB NOT NULL,
    waypoint_1_x BLOB NOT NULL,
    waypoint_1_y BLOB NOT NULL,
    waypoint_1_z BLOB NOT NULL,
    target_index INTEGER NOT NULL,
    arrival_radius BLOB NOT NULL
);
INSERT INTO npc_motion_state VALUES('ship.npc.active',X'00000000',X'00002042',X'00000c43',X'0000b4c3',X'00002042',X'00000c43',1,X'00004041');
INSERT INTO npc_motion_state VALUES('ship.npc.inactive',X'0000b443',X'0000a0c2',X'00005cc3',X'0000b443',X'0000a0c2',X'00005c43',1,X'00004041');
INSERT INTO npc_motion_state VALUES('ship.npc.2',X'00002042',X'00002041',X'0000be42',X'00002042',X'00002041',X'000020c1',1,X'00006041');
CREATE TABLE ship_modules (
    module_instance_id TEXT PRIMARY KEY,
    ship_id TEXT NOT NULL REFERENCES ships(ship_id),
    definition_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    slot_id TEXT NOT NULL,
    slot_kind TEXT NOT NULL,
    slot_ordinal INTEGER NOT NULL,
    installation_state TEXT NOT NULL,
    installation_ordinal INTEGER NOT NULL,
    installed_index INTEGER NOT NULL,
    hull BLOB NOT NULL,
    active INTEGER NOT NULL,
    UNIQUE(ship_id, installation_state, installation_ordinal)
);
INSERT INTO ship_modules VALUES('ship.player:module:scout_engine:1','ship.player','scout_engine','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','scout_engine_bay','internal',0,'installed',0,0,X'00007042',1);
INSERT INTO ship_modules VALUES('ship.player:module:scout_generator:2','ship.player','scout_generator','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','scout_generator_bay','internal',1,'installed',1,1,X'0000f041',1);
INSERT INTO ship_modules VALUES('ship.player:module:scout_capacitor:3','ship.player','scout_capacitor','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','scout_capacitor_bay','internal',2,'installed',2,2,X'0000a041',1);
INSERT INTO ship_modules VALUES('ship.player:module:scout_cargo:4','ship.player','scout_cargo','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','scout_cargo_bay','internal',3,'installed',3,3,X'00002041',1);
INSERT INTO ship_modules VALUES('ship.player:module:scout_fixed_pulse_module:5','ship.player','scout_fixed_pulse_module','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','scout_fixed_forward','hardpoint',0,'installed',4,4,X'0000a041',0);
INSERT INTO ship_modules VALUES('ship.player:module:turret_pulse_module:6','ship.player','turret_pulse_module','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','scout_external_turret','hardpoint',1,'installed',5,5,X'00000c42',0);
INSERT INTO ship_modules VALUES('ship.npc.active:module:standard_engine:1','ship.npc.active','standard_engine','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_engine_bay','internal',0,'installed',0,0,X'0000a042',1);
INSERT INTO ship_modules VALUES('ship.npc.active:module:standard_generator:2','ship.npc.active','standard_generator','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_generator_bay','internal',1,'installed',1,1,X'00002042',1);
INSERT INTO ship_modules VALUES('ship.npc.active:module:standard_capacitor:3','ship.npc.active','standard_capacitor','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_capacitor_bay','internal',2,'installed',2,2,X'0000f041',1);
INSERT INTO ship_modules VALUES('ship.npc.active:module:standard_cargo:4','ship.npc.active','standard_cargo','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_cargo_bay','internal',3,'installed',3,3,X'0000a041',1);
INSERT INTO ship_modules VALUES('ship.npc.active:module:fixed_pulse_module:5','ship.npc.active','fixed_pulse_module','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_fixed_forward','hardpoint',0,'installed',4,4,X'0000c841',0);
INSERT INTO ship_modules VALUES('ship.npc.active:module:turret_pulse_module:6','ship.npc.active','turret_pulse_module','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_rotating_turret','hardpoint',2,'installed',5,5,X'00000c42',0);
INSERT INTO ship_modules VALUES('ship.npc.inactive:module:standard_engine:1','ship.npc.inactive','standard_engine','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_engine_bay','internal',0,'installed',0,0,X'0000a042',1);
INSERT INTO ship_modules VALUES('ship.npc.inactive:module:standard_generator:2','ship.npc.inactive','standard_generator','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_generator_bay','internal',1,'installed',1,1,X'00002042',1);
INSERT INTO ship_modules VALUES('ship.npc.inactive:module:standard_capacitor:3','ship.npc.inactive','standard_capacitor','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_capacitor_bay','internal',2,'installed',2,2,X'0000f041',1);
INSERT INTO ship_modules VALUES('ship.npc.inactive:module:standard_cargo:4','ship.npc.inactive','standard_cargo','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_cargo_bay','internal',3,'installed',3,3,X'0000a041',1);
INSERT INTO ship_modules VALUES('ship.npc.inactive:module:fixed_pulse_module:5','ship.npc.inactive','fixed_pulse_module','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_fixed_forward','hardpoint',0,'installed',4,4,X'0000c841',0);
INSERT INTO ship_modules VALUES('ship.npc.inactive:module:turret_pulse_module:6','ship.npc.inactive','turret_pulse_module','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','standard_rotating_turret','hardpoint',2,'installed',5,5,X'00000c42',0);
INSERT INTO ship_modules VALUES('ship.npc.2:module:miner_engine:1','ship.npc.2','miner_engine','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_engine_bay','internal',0,'installed',0,0,X'0000c842',1);
INSERT INTO ship_modules VALUES('ship.npc.2:module:miner_generator:2','ship.npc.2','miner_generator','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_generator_bay','internal',1,'installed',1,1,X'00008c42',1);
INSERT INTO ship_modules VALUES('ship.npc.2:module:miner_capacitor:3','ship.npc.2','miner_capacitor','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_capacitor_bay','internal',2,'installed',2,2,X'00004842',1);
INSERT INTO ship_modules VALUES('ship.npc.2:module:miner_cargo:4','ship.npc.2','miner_cargo','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_cargo_bay','internal',3,'installed',3,3,X'00008c42',1);
INSERT INTO ship_modules VALUES('ship.npc.2:module:turret_pulse_module:5','ship.npc.2','turret_pulse_module','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_turret_0','hardpoint',0,'installed',4,4,X'00000c42',0);
INSERT INTO ship_modules VALUES('ship.npc.2:module:mining_laser:6','ship.npc.2','mining_laser','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_utility_0','hardpoint',1,'installed',5,5,X'0000c841',1);
INSERT INTO ship_modules VALUES('ship.npc.2:module:mining_laser:7','ship.npc.2','mining_laser','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_utility_1','hardpoint',2,'installed',6,6,X'0000c841',1);
INSERT INTO ship_modules VALUES('ship.npc.2:module:mining_laser:8','ship.npc.2','mining_laser','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_utility_2','hardpoint',3,'installed',7,7,X'0000c841',1);
INSERT INTO ship_modules VALUES('ship.npc.2:module:turret_pulse_module:9','ship.npc.2','turret_pulse_module','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','miner_turret_1','hardpoint',4,'installed',8,8,X'00000c42',0);
CREATE TABLE stations (
    station_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    docking_radius BLOB NOT NULL,
    station_type_id TEXT,
    station_complex_id TEXT,
    faction_id TEXT,
    station_module_next_instance_id TEXT NOT NULL,
    buffer_volume BLOB NOT NULL,
    buffer_mass BLOB NOT NULL
);
INSERT INTO stations VALUES('station.alpha','sector.main',X'00009642',NULL,NULL,NULL,'4',X'00000043',X'00000043');
INSERT INTO stations VALUES('station.beta','sector.main',X'00009642',NULL,NULL,NULL,'4',X'00000043',X'00000043');
INSERT INTO stations VALUES('station.gamma','sector.main',X'00009642',NULL,NULL,NULL,'4',X'00000043',X'00000043');
CREATE TABLE station_modules (
    station_id TEXT NOT NULL REFERENCES stations(station_id),
    module_instance_id TEXT NOT NULL UNIQUE,
    definition_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    installation_ordinal INTEGER NOT NULL,
    hull BLOB NOT NULL,
    active INTEGER NOT NULL,
    repair_enabled INTEGER NOT NULL,
    repair_target_entity_id TEXT REFERENCES entities(entity_id),
    repair_target_module_id TEXT,
    PRIMARY KEY(station_id, module_instance_id),
    UNIQUE(station_id, installation_ordinal)
);
INSERT INTO station_modules VALUES('station.alpha','station.alpha:module:station_defense','station_defense','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,X'00004842',0,0,NULL,NULL);
INSERT INTO station_modules VALUES('station.alpha','station.alpha:module:repair_bay','repair_bay','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',1,X'00002042',0,0,NULL,NULL);
INSERT INTO station_modules VALUES('station.alpha','station.alpha:module:production_bay','production_bay','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',2,X'00008c42',0,0,NULL,NULL);
INSERT INTO station_modules VALUES('station.beta','station.beta:module:station_defense','station_defense','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,X'00004842',0,0,NULL,NULL);
INSERT INTO station_modules VALUES('station.beta','station.beta:module:repair_bay','repair_bay','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',1,X'00002042',0,0,NULL,NULL);
INSERT INTO station_modules VALUES('station.beta','station.beta:module:production_bay','production_bay','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',2,X'00008c42',0,0,NULL,NULL);
INSERT INTO station_modules VALUES('station.gamma','station.gamma:module:station_defense','station_defense','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,X'00004842',0,0,NULL,NULL);
INSERT INTO station_modules VALUES('station.gamma','station.gamma:module:repair_bay','repair_bay','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',1,X'00002042',0,0,NULL,NULL);
INSERT INTO station_modules VALUES('station.gamma','station.gamma:module:production_bay','production_bay','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',2,X'00008c42',0,0,NULL,NULL);
CREATE TABLE weapon_runtime (
    weapon_runtime_id TEXT PRIMARY KEY,
    owner_entity_id TEXT NOT NULL REFERENCES entities(entity_id),
    state_scope TEXT NOT NULL,
    slot_id TEXT,
    slot_ordinal INTEGER NOT NULL,
    definition_id TEXT,
    module_instance_id TEXT,
    target_entity_id TEXT REFERENCES entities(entity_id),
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    auto_acquire INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    triggered INTEGER NOT NULL,
    aim_x BLOB NOT NULL,
    aim_y BLOB NOT NULL,
    aim_z BLOB NOT NULL,
    charge BLOB NOT NULL,
    cooldown_remaining BLOB NOT NULL,
    ammo INTEGER NOT NULL,
    energy_demand BLOB
);
INSERT INTO weapon_runtime VALUES('ship.player:current:scout_fixed_forward','ship.player','current','scout_fixed_forward',0,'scout_fixed_forward','ship.player:module:scout_fixed_pulse_module:5','ship.npc.active','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,1,0,X'00000000',X'00000000',X'000080bf',X'0000003f',X'0000803e',117,NULL);
INSERT INTO weapon_runtime VALUES('ship.player:current:scout_external_turret','ship.player','current','scout_external_turret',1,'scout_external_turret','ship.player:module:turret_pulse_module:6','ship.npc.active','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,1,0,X'00000000',X'00000000',X'000080bf',X'0000003f',X'0000803e',76,NULL);
INSERT INTO weapon_runtime VALUES('station.alpha:current:station_defense_turret','station.alpha','current','station_defense_turret',0,'station_defense_turret','station.alpha:module:station_defense',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',80,X'00000000');
INSERT INTO weapon_runtime VALUES('station.beta:current:station_defense_turret','station.beta','current','station_defense_turret',0,'station_defense_turret','station.beta:module:station_defense',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',80,X'00000000');
INSERT INTO weapon_runtime VALUES('station.gamma:current:station_defense_turret','station.gamma','current','station_defense_turret',0,'station_defense_turret','station.gamma:module:station_defense',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',80,X'00000000');
INSERT INTO weapon_runtime VALUES('ship.npc.active:current:standard_fixed_forward','ship.npc.active','current','standard_fixed_forward',0,'standard_fixed_forward','ship.npc.active:module:fixed_pulse_module:5',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',120,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.active:current:standard_external_fixed','ship.npc.active','current','standard_external_fixed',1,'standard_external_fixed',NULL,NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',0,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.active:current:standard_rotating_turret','ship.npc.active','current','standard_rotating_turret',2,'standard_rotating_turret','ship.npc.active:module:turret_pulse_module:6',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',80,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.inactive:current:standard_fixed_forward','ship.npc.inactive','current','standard_fixed_forward',0,'standard_fixed_forward','ship.npc.inactive:module:fixed_pulse_module:5',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',120,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.inactive:current:standard_external_fixed','ship.npc.inactive','current','standard_external_fixed',1,'standard_external_fixed',NULL,NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',0,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.inactive:current:standard_rotating_turret','ship.npc.inactive','current','standard_rotating_turret',2,'standard_rotating_turret','ship.npc.inactive:module:turret_pulse_module:6',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',80,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.2:current:miner_turret_0','ship.npc.2','current','miner_turret_0',0,'miner_turret_0','ship.npc.2:module:turret_pulse_module:5',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',80,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.2:current:miner_utility_0','ship.npc.2','current','miner_utility_0',1,'miner_utility_0','ship.npc.2:module:mining_laser:6',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,1,0,X'00000000',X'00000000',X'000080bf',X'0000a040',X'00000000',0,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.2:current:miner_utility_1','ship.npc.2','current','miner_utility_1',2,'miner_utility_1','ship.npc.2:module:mining_laser:7',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,1,0,X'00000000',X'00000000',X'000080bf',X'54555540',X'00000000',0,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.2:current:miner_utility_2','ship.npc.2','current','miner_utility_2',3,'miner_utility_2','ship.npc.2:module:mining_laser:8',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,1,0,X'00000000',X'00000000',X'000080bf',X'5455d53f',X'00000000',0,NULL);
INSERT INTO weapon_runtime VALUES('ship.npc.2:current:miner_turret_1','ship.npc.2','current','miner_turret_1',4,'miner_turret_1','ship.npc.2:module:turret_pulse_module:9',NULL,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,0,X'00000000',X'00000000',X'000080bf',X'00000000',X'00000000',80,NULL);
CREATE TABLE production_runtime (
    station_module_id TEXT PRIMARY KEY,
    station_id TEXT NOT NULL,
    recipe_id TEXT,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    running INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    progress_seconds BLOB NOT NULL,
    energy_invested BLOB NOT NULL,
    completed INTEGER NOT NULL,
    pending_reported INTEGER NOT NULL,
    FOREIGN KEY(station_id, station_module_id)
        REFERENCES station_modules(station_id, module_instance_id),
    UNIQUE(station_id, station_module_id)
);
INSERT INTO production_runtime VALUES('station.alpha:module:production_bay','station.alpha','alloy_from_ore','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,X'00000000',X'00000000',0,0);
INSERT INTO production_runtime VALUES('station.beta:module:production_bay','station.beta','alloy_from_ore','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,X'00000000',X'00000000',0,0);
INSERT INTO production_runtime VALUES('station.gamma:module:production_bay','station.gamma','alloy_from_ore','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',0,0,X'00000000',X'00000000',0,0);
CREATE TABLE production_reservations (
    station_module_id TEXT NOT NULL,
    station_id TEXT NOT NULL,
    stack_ordinal INTEGER NOT NULL,
    resource_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    quantity BLOB NOT NULL,
    PRIMARY KEY(station_module_id, stack_ordinal),
    FOREIGN KEY(station_id, station_module_id)
        REFERENCES production_runtime(station_id, station_module_id)
);
CREATE TABLE pending_outputs (
    station_module_id TEXT NOT NULL,
    station_id TEXT NOT NULL,
    output_ordinal INTEGER NOT NULL,
    resource_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    quantity BLOB NOT NULL,
    PRIMARY KEY(station_module_id, output_ordinal),
    FOREIGN KEY(station_id, station_module_id)
        REFERENCES production_runtime(station_id, station_module_id)
);
CREATE TABLE cargo_holds (
    cargo_hold_id TEXT PRIMARY KEY,
    owner_entity_id TEXT NOT NULL REFERENCES entities(entity_id),
    hold_kind TEXT NOT NULL,
    volume_capacity BLOB NOT NULL,
    mass_capacity BLOB NOT NULL,
    UNIQUE(owner_entity_id, hold_kind)
);
INSERT INTO cargo_holds VALUES('ship.player:cargo:ship','ship.player','ship',X'0000dc42',X'0000dc42');
INSERT INTO cargo_holds VALUES('station.alpha:cargo:station','station.alpha','station',X'00401c46',X'00401c46');
INSERT INTO cargo_holds VALUES('station.beta:cargo:station','station.beta','station',X'00401c46',X'00401c46');
INSERT INTO cargo_holds VALUES('station.gamma:cargo:station','station.gamma','station',X'00401c46',X'00401c46');
INSERT INTO cargo_holds VALUES('ship.npc.active:cargo:ship','ship.npc.active','ship',X'00007043',X'00007043');
INSERT INTO cargo_holds VALUES('ship.npc.inactive:cargo:ship','ship.npc.inactive','ship',X'00007043',X'00007043');
INSERT INTO cargo_holds VALUES('ship.npc.2:cargo:ship','ship.npc.2','ship',X'00000000',X'00000000');
CREATE TABLE cargo_stacks (
    cargo_hold_id TEXT NOT NULL REFERENCES cargo_holds(cargo_hold_id),
    stack_ordinal INTEGER NOT NULL,
    resource_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    quantity BLOB NOT NULL,
    PRIMARY KEY(cargo_hold_id, stack_ordinal)
);
INSERT INTO cargo_stacks VALUES('station.alpha:cargo:station',0,'ore','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'0000a041');
INSERT INTO cargo_stacks VALUES('station.alpha:cargo:station',1,'food','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'00000041');
INSERT INTO cargo_stacks VALUES('station.alpha:cargo:station',2,'alloy','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'00008040');
INSERT INTO cargo_stacks VALUES('station.beta:cargo:station',0,'ore','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'0000a041');
INSERT INTO cargo_stacks VALUES('station.beta:cargo:station',1,'food','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'00000041');
INSERT INTO cargo_stacks VALUES('station.beta:cargo:station',2,'alloy','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'00008040');
INSERT INTO cargo_stacks VALUES('station.gamma:cargo:station',0,'ore','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'0000a041');
INSERT INTO cargo_stacks VALUES('station.gamma:cargo:station',1,'food','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'00000041');
INSERT INTO cargo_stacks VALUES('station.gamma:cargo:station',2,'alloy','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',X'00008040');
CREATE TABLE energy_states (
    owner_entity_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    stored BLOB NOT NULL,
    capacity BLOB NOT NULL,
    generation_rate BLOB NOT NULL,
    last_generation BLOB NOT NULL,
    last_requested BLOB NOT NULL,
    last_allocated BLOB NOT NULL,
    last_stored_before BLOB NOT NULL,
    last_curtailed BLOB NOT NULL,
    propulsion_supply_ratio BLOB NOT NULL,
    station_module_limits_enforced INTEGER NOT NULL
);
INSERT INTO energy_states VALUES('ship.player',X'0000f042',X'0000f042',X'0000c842',X'00000000',X'00000000',X'00000000',X'0000f042',X'00000000',X'0000803f',0);
INSERT INTO energy_states VALUES('station.alpha',X'0000c842',X'0000c842',X'0000a041',X'00000000',X'00000000',X'00000000',X'0000c842',X'00000000',X'0000803f',0);
INSERT INTO energy_states VALUES('station.beta',X'0000c842',X'0000c842',X'0000a041',X'00000000',X'00000000',X'00000000',X'0000c842',X'00000000',X'0000803f',0);
INSERT INTO energy_states VALUES('station.gamma',X'0000c842',X'0000c842',X'0000a041',X'00000000',X'00000000',X'00000000',X'0000c842',X'00000000',X'0000803f',0);
INSERT INTO energy_states VALUES('ship.npc.active',X'00007043',X'00007043',X'0000f042',X'00000000',X'00000000',X'00000000',X'00007043',X'00000000',X'0000803f',0);
INSERT INTO energy_states VALUES('ship.npc.inactive',X'00007043',X'00007043',X'0000f042',X'00000000',X'00000000',X'00000000',X'00007043',X'00000000',X'0000803f',0);
INSERT INTO energy_states VALUES('ship.npc.2',X'00007043',X'00007043',X'00001643',X'00000000',X'00000000',X'00000000',X'00007043',X'00000000',X'0000803f',0);
CREATE TABLE energy_allocations (
    owner_entity_id TEXT NOT NULL,
    tick INTEGER NOT NULL,
    consumer_key TEXT NOT NULL,
    consumer_kind TEXT NOT NULL,
    consumer_entity_id TEXT REFERENCES entities(entity_id),
    consumer_module_id TEXT,
    consumer_slot_id TEXT,
    consumer_slot_ordinal INTEGER,
    consumer_ordinal INTEGER NOT NULL,
    priority INTEGER NOT NULL,
    definition_order INTEGER NOT NULL,
    requested_rate BLOB NOT NULL,
    requested_energy BLOB NOT NULL,
    allocated_energy BLOB NOT NULL,
    allocated_rate BLOB NOT NULL,
    supply_ratio BLOB NOT NULL,
    PRIMARY KEY(owner_entity_id, tick, consumer_key),
    UNIQUE(owner_entity_id, tick, consumer_ordinal),
    FOREIGN KEY(owner_entity_id) REFERENCES energy_states(owner_entity_id)
);
CREATE TABLE station_hull (
    station_id TEXT PRIMARY KEY REFERENCES stations(station_id),
    hull BLOB NOT NULL,
    hull_max BLOB NOT NULL
);
INSERT INTO station_hull VALUES('station.alpha',X'00007a44',X'00007a44');
INSERT INTO station_hull VALUES('station.beta',X'00007a44',X'00007a44');
INSERT INTO station_hull VALUES('station.gamma',X'00007a44',X'00007a44');
CREATE TABLE station_inventories (
    station_inventory_id TEXT PRIMARY KEY,
    station_id TEXT NOT NULL UNIQUE REFERENCES stations(station_id),
    cargo_hold_id TEXT NOT NULL UNIQUE REFERENCES cargo_holds(cargo_hold_id),
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    allow_load INTEGER NOT NULL,
    allow_unload INTEGER NOT NULL,
    allowed_classes BLOB NOT NULL,
    offered_classes BLOB NOT NULL
);
INSERT INTO station_inventories VALUES('station.alpha:inventory','station.alpha','station.alpha:cargo:station','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',1,1,X'',X'000000036f726500000004666f6f6400000005616c6c6f79');
INSERT INTO station_inventories VALUES('station.beta:inventory','station.beta','station.beta:cargo:station','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',1,1,X'',X'000000036f726500000004666f6f6400000005616c6c6f79');
INSERT INTO station_inventories VALUES('station.gamma:inventory','station.gamma','station.gamma:cargo:station','navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',1,1,X'',X'000000036f726500000004666f6f6400000005616c6c6f79');
CREATE TABLE command_queue (
    world_id TEXT NOT NULL,
    shard_id TEXT NOT NULL,
    queue_sequence INTEGER NOT NULL,
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    sector_id TEXT NOT NULL,
    command_id TEXT NOT NULL UNIQUE,
    enqueued_tick INTEGER NOT NULL,
    command_type TEXT NOT NULL,
    phase TEXT NOT NULL,
    payload BLOB NOT NULL,
    payload_hash TEXT NOT NULL,
    issuer_id TEXT,
    idempotency_key TEXT,
    ship_entity_id TEXT,
    station_entity_id TEXT,
    owner_entity_id TEXT,
    target_entity_id TEXT,
    definition_id TEXT,
    resource_id TEXT,
    recipe_id TEXT,
    slot_id TEXT,
    slot_kind TEXT,
    slot_ordinal INTEGER,
    module_instance_id TEXT,
    repair_module_instance_id TEXT,
    target_module_instance_id TEXT,
    quantity BLOB,
    direction TEXT,
    flag_value INTEGER,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    result TEXT,
    receipt BLOB,
    drain_offset INTEGER,
    PRIMARY KEY(world_id, shard_id, queue_sequence)
);
INSERT INTO command_queue VALUES('world.local','local',0,'save.pre-weapons','sector.main','command.1',42,'set_weapon_trigger','pre_station',X'00000000000000127365745f776561706f6e5f74726967676572000000000000000b736869702e706c61796572000000000000001373636f75745f66697865645f666f7277617264000000000000000968617264706f696e7401','5613e9c35aabccd2e672ad95648928f22a647c0f445f6fdce7677509b372749d',NULL,NULL,'ship.player',NULL,NULL,NULL,NULL,NULL,NULL,'scout_fixed_forward','hardpoint',0,NULL,NULL,NULL,NULL,NULL,1,'navpoint-m2',1,'ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad',NULL,NULL,NULL);
CREATE TABLE legacy_id_mappings (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    owner_id TEXT NOT NULL,
    legacy_kind TEXT NOT NULL,
    legacy_id TEXT NOT NULL,
    new_stable_id TEXT NOT NULL,
    migration_id TEXT,
    PRIMARY KEY(save_id, owner_id, legacy_kind, legacy_id)
);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.player','ship_module_local_id','1','ship.player:module:scout_engine:1',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.player','ship_module_local_id','2','ship.player:module:scout_generator:2',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.player','ship_module_local_id','3','ship.player:module:scout_capacitor:3',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.player','ship_module_local_id','4','ship.player:module:scout_cargo:4',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.player','ship_module_local_id','5','ship.player:module:scout_fixed_pulse_module:5',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.player','ship_module_local_id','6','ship.player:module:turret_pulse_module:6',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.alpha','station_local_id','0','station.alpha',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.alpha','station_module_local_id','1','station.alpha:module:station_defense',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.alpha','station_module_local_id','2','station.alpha:module:repair_bay',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.alpha','station_module_local_id','3','station.alpha:module:production_bay',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.beta','station_local_id','1','station.beta',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.beta','station_module_local_id','1','station.beta:module:station_defense',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.beta','station_module_local_id','2','station.beta:module:repair_bay',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.beta','station_module_local_id','3','station.beta:module:production_bay',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.gamma','station_local_id','2','station.gamma',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.gamma','station_module_local_id','1','station.gamma:module:station_defense',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.gamma','station_module_local_id','2','station.gamma:module:repair_bay',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','station.gamma','station_module_local_id','3','station.gamma:module:production_bay',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.active','ship_module_local_id','1','ship.npc.active:module:standard_engine:1',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.active','ship_module_local_id','2','ship.npc.active:module:standard_generator:2',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.active','ship_module_local_id','3','ship.npc.active:module:standard_capacitor:3',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.active','ship_module_local_id','4','ship.npc.active:module:standard_cargo:4',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.active','ship_module_local_id','5','ship.npc.active:module:fixed_pulse_module:5',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.active','ship_module_local_id','6','ship.npc.active:module:turret_pulse_module:6',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.inactive','ship_module_local_id','1','ship.npc.inactive:module:standard_engine:1',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.inactive','ship_module_local_id','2','ship.npc.inactive:module:standard_generator:2',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.inactive','ship_module_local_id','3','ship.npc.inactive:module:standard_capacitor:3',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.inactive','ship_module_local_id','4','ship.npc.inactive:module:standard_cargo:4',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.inactive','ship_module_local_id','5','ship.npc.inactive:module:fixed_pulse_module:5',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.inactive','ship_module_local_id','6','ship.npc.inactive:module:turret_pulse_module:6',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','1','ship.npc.2:module:miner_engine:1',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','2','ship.npc.2:module:miner_generator:2',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','3','ship.npc.2:module:miner_capacitor:3',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','4','ship.npc.2:module:miner_cargo:4',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','5','ship.npc.2:module:turret_pulse_module:5',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','6','ship.npc.2:module:mining_laser:6',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','7','ship.npc.2:module:mining_laser:7',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','8','ship.npc.2:module:mining_laser:8',NULL);
INSERT INTO legacy_id_mappings VALUES('save.pre-weapons','ship.npc.2','ship_module_local_id','9','ship.npc.2:module:turret_pulse_module:9',NULL);
CREATE TABLE rng_streams (
    world_id TEXT NOT NULL,
    shard_id TEXT NOT NULL,
    rng_stream_id TEXT NOT NULL,
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    algorithm_version TEXT NOT NULL,
    state_words BLOB NOT NULL,
    counter INTEGER NOT NULL,
    draw_count INTEGER NOT NULL,
    tick INTEGER NOT NULL,
    PRIMARY KEY(world_id, shard_id, rng_stream_id)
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
INSERT INTO content_package_manifest VALUES('navpoint-m2-sqlite',1,'navpoint-m2','ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','sqlite/1','implemented_m2','pinned','navpoint_simulation::definitions@0.1.0');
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
CREATE TABLE schema_migrations (
    migration_id TEXT PRIMARY KEY,
    save_id TEXT REFERENCES save_meta(save_id),
    from_schema_version INTEGER,
    to_schema_version INTEGER NOT NULL,
    from_content_version INTEGER,
    to_content_version INTEGER NOT NULL,
    status TEXT NOT NULL,
    tick INTEGER,
    transform_hash TEXT,
    error TEXT
);
CREATE TABLE deposit_instances (
    deposit_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    deposit_type_id TEXT NOT NULL,
    remaining_quantity BLOB,
    depleted INTEGER,
    respawn_event_id TEXT
);
CREATE TABLE mining_runtime (
    mining_runtime_id TEXT PRIMARY KEY,
    ship_id TEXT REFERENCES ships(ship_id),
    module_instance_id TEXT,
    weapon_runtime_id TEXT,
    deposit_id TEXT,
    allocated_energy BLOB,
    progress BLOB,
    yield_remainder BLOB,
    cargo_hold_id TEXT,
    command_id TEXT
);
CREATE TABLE station_trade_offers (
    station_id TEXT NOT NULL REFERENCES stations(station_id),
    resource_id TEXT NOT NULL,
    offer_version INTEGER NOT NULL,
    unreserved_quantity BLOB NOT NULL,
    offered_classes BLOB,
    ask_price BLOB,
    bid_price BLOB,
    reservation_id TEXT,
    valid_until_tick INTEGER,
    PRIMARY KEY(station_id, resource_id, offer_version)
);
CREATE TABLE credit_accounts (
    account_id TEXT PRIMARY KEY,
    owner_kind TEXT NOT NULL,
    owner_id TEXT NOT NULL,
    currency TEXT NOT NULL,
    balance BLOB NOT NULL,
    version INTEGER NOT NULL
);
CREATE TABLE trade_transactions (
    transaction_id TEXT PRIMARY KEY,
    station_id TEXT NOT NULL,
    resource_id TEXT NOT NULL,
    offer_version INTEGER NOT NULL,
    quantity BLOB NOT NULL,
    price BLOB,
    tick INTEGER NOT NULL,
    command_id TEXT,
    status TEXT NOT NULL
);
CREATE TABLE trade_ledger_entries (
    ledger_entry_id TEXT PRIMARY KEY,
    transaction_id TEXT NOT NULL REFERENCES trade_transactions(transaction_id),
    account_id TEXT REFERENCES credit_accounts(account_id),
    cargo_hold_id TEXT REFERENCES cargo_holds(cargo_hold_id),
    resource_id TEXT,
    resource_delta BLOB,
    credit_delta BLOB,
    entry_kind TEXT NOT NULL,
    reversal_of TEXT REFERENCES trade_ledger_entries(ledger_entry_id)
);
CREATE TABLE persistent_orders (
    order_id TEXT PRIMARY KEY,
    ship_id TEXT REFERENCES ships(ship_id),
    fleet_id TEXT,
    command_id TEXT,
    order_type TEXT NOT NULL,
    state TEXT NOT NULL,
    priority INTEGER NOT NULL,
    created_tick INTEGER NOT NULL,
    updated_tick INTEGER NOT NULL
);
CREATE TABLE order_waypoints (
    waypoint_id TEXT PRIMARY KEY,
    order_id TEXT NOT NULL REFERENCES persistent_orders(order_id),
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    position_x BLOB NOT NULL,
    position_y BLOB NOT NULL,
    position_z BLOB NOT NULL,
    waypoint_ordinal INTEGER NOT NULL,
    arrival_radius BLOB NOT NULL,
    action TEXT
);
CREATE TABLE fleets (
    fleet_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    faction_id TEXT,
    leader_ship_id TEXT REFERENCES ships(ship_id),
    control_mode TEXT NOT NULL,
    formation_id TEXT,
    origin TEXT
);
CREATE TABLE fleet_memberships (
    membership_id TEXT PRIMARY KEY,
    fleet_id TEXT NOT NULL REFERENCES fleets(fleet_id),
    ship_id TEXT NOT NULL REFERENCES ships(ship_id),
    role TEXT NOT NULL,
    join_tick INTEGER NOT NULL,
    leave_tick INTEGER
);
CREATE TABLE focus_fire_orders (
    order_id TEXT PRIMARY KEY REFERENCES persistent_orders(order_id),
    target_entity_id TEXT NOT NULL REFERENCES entities(entity_id),
    target_module_id TEXT,
    priority INTEGER NOT NULL,
    state TEXT NOT NULL
);
CREATE TABLE reinforcement_requests (
    request_id TEXT PRIMARY KEY,
    fleet_id TEXT NOT NULL REFERENCES fleets(fleet_id),
    origin_sector_id TEXT REFERENCES sectors(sector_id),
    target_sector_id TEXT REFERENCES sectors(sector_id),
    station_id TEXT REFERENCES stations(station_id),
    state TEXT NOT NULL,
    tick INTEGER NOT NULL
);
CREATE TABLE contracts (
    contract_id TEXT PRIMARY KEY,
    contract_type TEXT NOT NULL,
    start_station_id TEXT REFERENCES stations(station_id),
    target_station_id TEXT REFERENCES stations(station_id),
    faction_id TEXT,
    state TEXT NOT NULL,
    deadline_tick INTEGER,
    reward BLOB
);
CREATE TABLE passengers (
    passenger_id TEXT PRIMARY KEY,
    contract_id TEXT NOT NULL REFERENCES contracts(contract_id),
    current_entity_id TEXT REFERENCES entities(entity_id),
    current_station_id TEXT REFERENCES stations(station_id),
    boarding_station_id TEXT REFERENCES stations(station_id),
    alighting_station_id TEXT REFERENCES stations(station_id),
    state TEXT NOT NULL
);
CREATE TABLE contract_items (
    contract_item_id TEXT PRIMARY KEY,
    contract_id TEXT NOT NULL REFERENCES contracts(contract_id),
    resource_id TEXT,
    service_id TEXT,
    quantity BLOB NOT NULL,
    cargo_hold_id TEXT REFERENCES cargo_holds(cargo_hold_id),
    state TEXT NOT NULL
);
CREATE TABLE faction_reputation (
    faction_id TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    scope TEXT NOT NULL,
    value BLOB NOT NULL,
    tick INTEGER NOT NULL,
    reason TEXT,
    PRIMARY KEY(faction_id, subject_id, scope)
);
CREATE TABLE faction_research (
    faction_id TEXT NOT NULL,
    research_id TEXT NOT NULL,
    state TEXT NOT NULL,
    progress BLOB NOT NULL,
    start_tick INTEGER,
    end_tick INTEGER,
    outpost_id TEXT,
    PRIMARY KEY(faction_id, research_id)
);
CREATE TABLE diplomacy_relations (
    faction_a_id TEXT NOT NULL,
    faction_b_id TEXT NOT NULL,
    state TEXT NOT NULL,
    standing BLOB,
    valid_from_tick INTEGER,
    valid_to_tick INTEGER,
    policy_version INTEGER NOT NULL,
    PRIMARY KEY(faction_a_id, faction_b_id),
    CHECK(faction_a_id < faction_b_id)
);
CREATE TABLE diplomacy_events (
    diplomacy_event_id TEXT PRIMARY KEY,
    faction_a_id TEXT NOT NULL,
    faction_b_id TEXT NOT NULL,
    old_state TEXT,
    new_state TEXT NOT NULL,
    tick INTEGER NOT NULL,
    cause TEXT,
    command_id TEXT,
    FOREIGN KEY(faction_a_id, faction_b_id)
        REFERENCES diplomacy_relations(faction_a_id, faction_b_id)
);
CREATE TABLE outposts (
    outpost_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    faction_id TEXT NOT NULL,
    station_complex_id TEXT,
    state TEXT NOT NULL,
    founded_tick INTEGER NOT NULL
);
CREATE TABLE trade_routes (
    trade_route_id TEXT PRIMARY KEY,
    owner_id TEXT NOT NULL,
    ship_id TEXT REFERENCES ships(ship_id),
    fleet_id TEXT REFERENCES fleets(fleet_id),
    state TEXT NOT NULL,
    current_leg INTEGER,
    schedule BLOB
);
CREATE TABLE trade_route_legs (
    trade_route_id TEXT NOT NULL REFERENCES trade_routes(trade_route_id),
    leg_ordinal INTEGER NOT NULL,
    start_station_id TEXT REFERENCES stations(station_id),
    target_station_id TEXT REFERENCES stations(station_id),
    sector_id TEXT REFERENCES sectors(sector_id),
    gate_link_id TEXT,
    resource_id TEXT,
    quantity_rule BLOB,
    price_rule BLOB,
    PRIMARY KEY(trade_route_id, leg_ordinal)
);
CREATE TABLE faction_consequences (
    consequence_id TEXT PRIMARY KEY,
    faction_id TEXT NOT NULL,
    effect_kind TEXT NOT NULL,
    target_reference TEXT NOT NULL,
    state TEXT NOT NULL,
    valid_from_tick INTEGER,
    valid_to_tick INTEGER,
    policy_version INTEGER NOT NULL,
    cause_event_id TEXT
);
CREATE TABLE npc_identities (
    npc_id TEXT PRIMARY KEY,
    ship_id TEXT UNIQUE REFERENCES ships(ship_id),
    faction_id TEXT,
    template_id TEXT NOT NULL,
    spawn_seed TEXT NOT NULL,
    lifecycle_state TEXT NOT NULL,
    created_tick INTEGER NOT NULL
);
CREATE TABLE npc_lifecycle_events (
    npc_lifecycle_event_id TEXT PRIMARY KEY,
    npc_id TEXT NOT NULL REFERENCES npc_identities(npc_id),
    event_type TEXT NOT NULL,
    tick INTEGER NOT NULL,
    cause TEXT,
    rng_stream_id TEXT,
    draw_counter INTEGER,
    triggering_event_id TEXT
);
CREATE TABLE simulation_presences (
    entity_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    sector_id TEXT REFERENCES sectors(sector_id),
    mode TEXT NOT NULL,
    budget_class TEXT NOT NULL,
    tick INTEGER NOT NULL
);
CREATE TABLE offscreen_states (
    entity_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    route_id TEXT,
    position_x BLOB,
    position_y BLOB,
    position_z BLOB,
    movement_state BLOB,
    combat_state BLOB,
    economy_state BLOB,
    accumulator BLOB,
    next_processing_tick INTEGER
);
CREATE TABLE economy_ticks (
    world_id TEXT NOT NULL,
    shard_id TEXT NOT NULL,
    tick INTEGER NOT NULL,
    scope_id TEXT NOT NULL,
    scope_kind TEXT NOT NULL,
    input_hash TEXT NOT NULL,
    output_hash TEXT NOT NULL,
    rng_counter INTEGER,
    status TEXT NOT NULL,
    PRIMARY KEY(world_id, shard_id, tick, scope_id)
);
CREATE TABLE random_events (
    event_id TEXT PRIMARY KEY,
    world_id TEXT NOT NULL,
    shard_id TEXT NOT NULL,
    event_type TEXT NOT NULL,
    sector_id TEXT REFERENCES sectors(sector_id),
    planned_tick INTEGER NOT NULL,
    rng_stream_id TEXT,
    draw_counter INTEGER,
    payload_hash TEXT NOT NULL,
    state TEXT NOT NULL
);
CREATE TABLE station_complexes (
    station_complex_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    location_x BLOB NOT NULL,
    location_y BLOB NOT NULL,
    location_z BLOB NOT NULL,
    bundle_type TEXT NOT NULL
);
CREATE TABLE station_role_assignments (
    station_role_assignment_id TEXT PRIMARY KEY,
    station_id TEXT REFERENCES stations(station_id),
    station_complex_id TEXT REFERENCES station_complexes(station_complex_id),
    station_type_id TEXT NOT NULL,
    scope TEXT NOT NULL,
    passenger_access INTEGER,
    inventory_scope TEXT,
    state TEXT NOT NULL
);
CREATE TABLE passenger_services (
    passenger_service_id TEXT PRIMARY KEY,
    station_role_assignment_id TEXT REFERENCES station_role_assignments(station_role_assignment_id),
    gate_endpoint_id TEXT,
    docking TEXT,
    waiting_area TEXT,
    boarding TEXT,
    alighting TEXT,
    basic_supply TEXT,
    contracts INTEGER,
    access_class TEXT
);
CREATE TABLE sector_hq_policies (
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    policy_version INTEGER NOT NULL,
    security_policy BLOB,
    customs_policy BLOB,
    gate_permissions BLOB,
    toll_policy BLOB,
    blockade_state TEXT,
    effective_tick INTEGER NOT NULL,
    is_current INTEGER NOT NULL,
    role_assignment_id TEXT,
    PRIMARY KEY(sector_id, policy_version)
);
CREATE TABLE faction_hq_policies (
    faction_id TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    diplomacy_policy BLOB,
    logistics_policy BLOB,
    credit_account_id TEXT REFERENCES credit_accounts(account_id),
    is_current INTEGER NOT NULL,
    role_assignment_id TEXT,
    PRIMARY KEY(faction_id, policy_version)
);
CREATE TABLE police_jurisdictions (
    jurisdiction_id TEXT PRIMARY KEY,
    police_station_id TEXT NOT NULL REFERENCES stations(station_id),
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    local_area BLOB NOT NULL,
    patrol_fleet_id TEXT REFERENCES fleets(fleet_id),
    sector_policy_version INTEGER NOT NULL
);
CREATE TABLE defense_assignments (
    defense_assignment_id TEXT PRIMARY KEY,
    defense_station_id TEXT NOT NULL REFERENCES stations(station_id),
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    gate_link_id TEXT,
    blockade_id TEXT,
    fleet_id TEXT REFERENCES fleets(fleet_id),
    delegated_rules BLOB
);
CREATE TABLE fleet_base_assignments (
    fleet_base_assignment_id TEXT PRIMARY KEY,
    base_station_id TEXT NOT NULL REFERENCES stations(station_id),
    fleet_id TEXT NOT NULL REFERENCES fleets(fleet_id),
    station_complex_id TEXT REFERENCES station_complexes(station_complex_id),
    command_scope TEXT NOT NULL,
    bundled_roles BLOB NOT NULL
);
CREATE TABLE gate_endpoints (
    endpoint_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    entity_id TEXT UNIQUE REFERENCES entities(entity_id),
    position_x BLOB NOT NULL,
    position_y BLOB NOT NULL,
    position_z BLOB NOT NULL,
    gate_class_id TEXT NOT NULL,
    approach_radius BLOB NOT NULL,
    docking_radius BLOB NOT NULL
);
CREATE TABLE gate_links (
    link_id TEXT PRIMARY KEY,
    gate_link_type_id TEXT NOT NULL,
    endpoint_a TEXT NOT NULL REFERENCES gate_endpoints(endpoint_id),
    endpoint_b TEXT NOT NULL REFERENCES gate_endpoints(endpoint_id),
    route_flags BLOB,
    CHECK(endpoint_a <> endpoint_b)
);
CREATE TABLE gate_runtime (
    gate_scope TEXT NOT NULL,
    gate_id TEXT NOT NULL,
    charge BLOB,
    cooldown BLOB,
    capacity INTEGER,
    congestion INTEGER,
    operational_state TEXT NOT NULL,
    PRIMARY KEY(gate_scope, gate_id)
);
CREATE TABLE gate_queue_entries (
    gate_scope TEXT NOT NULL,
    gate_id TEXT NOT NULL,
    queue_ordinal INTEGER NOT NULL,
    transit_id TEXT NOT NULL,
    enqueued_tick INTEGER NOT NULL,
    state TEXT NOT NULL,
    PRIMARY KEY(gate_scope, gate_id, queue_ordinal)
);
CREATE TABLE gate_transits (
    transit_id TEXT PRIMARY KEY,
    ship_id TEXT NOT NULL REFERENCES ships(ship_id),
    link_id TEXT NOT NULL REFERENCES gate_links(link_id),
    source_endpoint_id TEXT NOT NULL REFERENCES gate_endpoints(endpoint_id),
    target_endpoint_id TEXT NOT NULL REFERENCES gate_endpoints(endpoint_id),
    state TEXT NOT NULL,
    source_policy_version INTEGER,
    target_policy_version INTEGER,
    started_tick INTEGER,
    completed_tick INTEGER,
    exit_position_x BLOB,
    exit_position_y BLOB,
    exit_position_z BLOB,
    exit_velocity_x BLOB,
    exit_velocity_y BLOB,
    exit_velocity_z BLOB,
    command_id TEXT
);
CREATE TABLE gate_transit_bookings (
    booking_id TEXT PRIMARY KEY,
    transit_id TEXT NOT NULL REFERENCES gate_transits(transit_id),
    booking_kind TEXT NOT NULL,
    account_id TEXT REFERENCES credit_accounts(account_id),
    cargo_hold_id TEXT REFERENCES cargo_holds(cargo_hold_id),
    gate_scope TEXT,
    gate_id TEXT,
    delta BLOB NOT NULL,
    reservation_id TEXT,
    reversal_of TEXT REFERENCES gate_transit_bookings(booking_id)
);
CREATE TABLE customs_rules (
    sector_id TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    customs_rule_id TEXT NOT NULL,
    cargo_checks BLOB,
    passenger_checks BLOB,
    contract_checks BLOB,
    PRIMARY KEY(sector_id, policy_version, customs_rule_id),
    FOREIGN KEY(sector_id, policy_version)
        REFERENCES sector_hq_policies(sector_id, policy_version)
);
CREATE TABLE customs_inspections (
    customs_inspection_id TEXT PRIMARY KEY,
    transit_id TEXT NOT NULL REFERENCES gate_transits(transit_id),
    sector_id TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    customs_rule_id TEXT NOT NULL,
    controlling_station_id TEXT REFERENCES stations(station_id),
    controlling_gate_id TEXT,
    state TEXT NOT NULL,
    result TEXT,
    FOREIGN KEY(sector_id, policy_version, customs_rule_id)
        REFERENCES customs_rules(sector_id, policy_version, customs_rule_id)
);
CREATE TABLE toll_rules (
    sector_id TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    toll_rule_id TEXT NOT NULL,
    gate_link_type_id TEXT,
    gate_class_id TEXT,
    ship_class_id TEXT,
    formula BLOB,
    amount BLOB,
    PRIMARY KEY(sector_id, policy_version, toll_rule_id),
    FOREIGN KEY(sector_id, policy_version)
        REFERENCES sector_hq_policies(sector_id, policy_version)
);
CREATE TABLE blockades (
    blockade_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    gate_link_id TEXT REFERENCES gate_links(link_id),
    state TEXT NOT NULL,
    start_tick INTEGER NOT NULL,
    end_tick INTEGER,
    FOREIGN KEY(sector_id, policy_version)
        REFERENCES sector_hq_policies(sector_id, policy_version)
);
CREATE TABLE gate_permissions (
    gate_permission_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    subject_kind TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    endpoint_id TEXT REFERENCES gate_endpoints(endpoint_id),
    link_id TEXT REFERENCES gate_links(link_id),
    gate_class_id TEXT,
    permission TEXT NOT NULL,
    valid_from_tick INTEGER,
    valid_to_tick INTEGER,
    FOREIGN KEY(sector_id, policy_version)
        REFERENCES sector_hq_policies(sector_id, policy_version)
);
CREATE TABLE inactive_sector_state (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    is_planet_sector INTEGER NOT NULL DEFAULT 0,
    tick INTEGER NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id)
);
INSERT INTO inactive_sector_state VALUES('save.pre-weapons',2,1,0);
CREATE TABLE inactive_sector_stations (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    station_ordinal INTEGER NOT NULL,
    color_id INTEGER NOT NULL,
    pos_x BLOB NOT NULL,
    pos_y BLOB NOT NULL,
    pos_z BLOB NOT NULL,
    docking_radius BLOB NOT NULL,
    hull BLOB NOT NULL,
    hull_max BLOB NOT NULL,
    energy_stored BLOB NOT NULL,
    energy_capacity BLOB NOT NULL,
    energy_rate BLOB NOT NULL,
    cargo_volume_capacity BLOB NOT NULL,
    cargo_mass_capacity BLOB NOT NULL,
    buffer_volume BLOB NOT NULL,
    buffer_mass BLOB NOT NULL,
    permissions_allow_load INTEGER NOT NULL,
    permissions_allow_unload INTEGER NOT NULL,
    permissions_allowed_classes BLOB NOT NULL,
    offered_classes BLOB NOT NULL,
    modules_next_instance_id INTEGER NOT NULL,
    defense_enabled INTEGER NOT NULL,
    defense_auto_acquire INTEGER NOT NULL,
    defense_aim_x BLOB NOT NULL,
    defense_aim_y BLOB NOT NULL,
    defense_aim_z BLOB NOT NULL,
    defense_definition_index INTEGER NOT NULL,
    defense_energy_demand BLOB NOT NULL,
    defense_triggered INTEGER NOT NULL,
    defense_charge BLOB NOT NULL,
    defense_cooldown_remaining BLOB NOT NULL,
    defense_ammo INTEGER NOT NULL,
    defense_module_instance_id INTEGER,
    defense_definition_id TEXT,
    PRIMARY KEY (save_id, numeric_sector_id, station_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id)
        REFERENCES inactive_sector_state(save_id, numeric_sector_id)
);
INSERT INTO inactive_sector_stations VALUES('save.pre-weapons',2,0,0,X'00005cc3',X'00002042',X'0000a0c2',X'00009642',X'00007a44',X'00007a44',X'0000c842',X'0000c842',X'0000a041',X'00401c46',X'00401c46',X'00000043',X'00000043',1,1,X'',X'000000036f726500000004666f6f6400000005616c6c6f79',4,0,0,X'00000000',X'00000000',X'000080bf',0,X'00000000',0,X'00000000',X'00000000',80,1,'station_defense_turret');
INSERT INTO inactive_sector_stations VALUES('save.pre-weapons',2,1,1,X'00007043',X'000070c2',X'0000f042',X'00009642',X'00007a44',X'00007a44',X'0000c842',X'0000c842',X'0000a041',X'00401c46',X'00401c46',X'00000043',X'00000043',1,1,X'',X'000000036f726500000004666f6f6400000005616c6c6f79',4,0,0,X'00000000',X'00000000',X'000080bf',0,X'00000000',0,X'00000000',X'00000000',80,1,'station_defense_turret');
CREATE TABLE inactive_sector_station_modules (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    station_ordinal INTEGER NOT NULL,
    module_ordinal INTEGER NOT NULL,
    instance_id INTEGER NOT NULL,
    definition_id TEXT NOT NULL,
    hull BLOB NOT NULL,
    active INTEGER NOT NULL,
    repair_enabled INTEGER NOT NULL,
    prod_recipe_id TEXT,
    prod_running INTEGER NOT NULL,
    prod_enabled INTEGER NOT NULL,
    prod_progress_seconds BLOB NOT NULL,
    prod_energy_invested BLOB NOT NULL,
    prod_completed INTEGER NOT NULL,
    prod_pending_reported INTEGER NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, station_ordinal, module_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id, station_ordinal)
        REFERENCES inactive_sector_stations(save_id, numeric_sector_id, station_ordinal)
);
INSERT INTO inactive_sector_station_modules VALUES('save.pre-weapons',2,0,0,1,'station_defense',X'00004842',0,0,NULL,0,0,X'00000000',X'00000000',0,0);
INSERT INTO inactive_sector_station_modules VALUES('save.pre-weapons',2,0,1,2,'repair_bay',X'00002042',0,0,NULL,0,0,X'00000000',X'00000000',0,0);
INSERT INTO inactive_sector_station_modules VALUES('save.pre-weapons',2,0,2,3,'production_bay',X'00008c42',0,0,'alloy_from_ore',0,0,X'00000000',X'00000000',0,0);
INSERT INTO inactive_sector_station_modules VALUES('save.pre-weapons',2,1,0,1,'station_defense',X'00004842',0,0,NULL,0,0,X'00000000',X'00000000',0,0);
INSERT INTO inactive_sector_station_modules VALUES('save.pre-weapons',2,1,1,2,'repair_bay',X'00002042',0,0,NULL,0,0,X'00000000',X'00000000',0,0);
INSERT INTO inactive_sector_station_modules VALUES('save.pre-weapons',2,1,2,3,'production_bay',X'00008c42',0,0,'alloy_from_ore',0,0,X'00000000',X'00000000',0,0);
CREATE TABLE inactive_sector_station_module_cargo (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    station_ordinal INTEGER NOT NULL,
    module_ordinal INTEGER NOT NULL,
    stack_kind TEXT NOT NULL,
    stack_ordinal INTEGER NOT NULL,
    cargo_id TEXT NOT NULL,
    quantity BLOB NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, station_ordinal, module_ordinal, stack_kind, stack_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id, station_ordinal, module_ordinal)
        REFERENCES inactive_sector_station_modules(save_id, numeric_sector_id, station_ordinal, module_ordinal)
);
CREATE TABLE inactive_sector_npcs (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    class_id TEXT NOT NULL DEFAULT 'standard',
    pos_x BLOB NOT NULL,
    pos_y BLOB NOT NULL,
    pos_z BLOB NOT NULL,
    vel_x BLOB NOT NULL,
    vel_y BLOB NOT NULL,
    vel_z BLOB NOT NULL,
    yaw BLOB NOT NULL,
    pitch BLOB NOT NULL,
    active INTEGER NOT NULL,
    wp0_x BLOB NOT NULL,
    wp0_y BLOB NOT NULL,
    wp0_z BLOB NOT NULL,
    wp1_x BLOB NOT NULL,
    wp1_y BLOB NOT NULL,
    wp1_z BLOB NOT NULL,
    target_index INTEGER NOT NULL,
    arrival_radius BLOB NOT NULL,
    hull BLOB NOT NULL,
    propulsion_supply_ratio BLOB NOT NULL,
    last_propulsion_demand BLOB NOT NULL,
    energy_stored BLOB NOT NULL,
    energy_capacity BLOB NOT NULL,
    energy_rate BLOB NOT NULL,
    cargo_volume_capacity BLOB NOT NULL,
    cargo_mass_capacity BLOB NOT NULL,
    modules_next_instance_id INTEGER NOT NULL,
    trader_home_sector INTEGER,
    trader_sell_sector INTEGER,
    trader_cargo_id TEXT,
    trader_quantity BLOB,
    trader_phase INTEGER,
    trader_arrival_radius BLOB,
    trader_speed BLOB,
    miner_home_sector INTEGER,
    miner_sell_sector INTEGER,
    miner_asteroid_id INTEGER,
    miner_phase INTEGER,
    miner_mining_range BLOB,
    miner_standoff_distance BLOB,
    miner_arrival_radius BLOB,
    miner_speed BLOB,
    miner_full_threshold BLOB,
    miner_charge_seconds BLOB,
    miner_pulse_seconds BLOB,
    miner_yield_per_pulse BLOB,
    miner_ore_buffer BLOB,
    PRIMARY KEY (save_id, numeric_sector_id, npc_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id)
        REFERENCES inactive_sector_state(save_id, numeric_sector_id)
);
INSERT INTO inactive_sector_npcs VALUES('save.pre-weapons',2,0,'standard',X'00000000',X'0000a041',X'00000000',X'00009042',X'00000000',X'00000000',X'db0fc9bf',X'00000000',1,X'000070c3',X'0000a041',X'00000000',X'00007043',X'0000a041',X'00000000',1,X'00008041',X'00803644',X'0000803f',X'00000000',X'00007043',X'00007043',X'0000f042',X'00007043',X'00007043',7,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
CREATE TABLE inactive_sector_npc_modules (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    is_stowed INTEGER NOT NULL,
    module_ordinal INTEGER NOT NULL,
    installed_index INTEGER NOT NULL,
    instance_id INTEGER NOT NULL,
    definition_id TEXT NOT NULL,
    slot_kind TEXT NOT NULL,
    slot_ordinal INTEGER NOT NULL,
    hull BLOB NOT NULL,
    active INTEGER NOT NULL,
    hp_definition_index INTEGER,
    hp_module_instance_id INTEGER,
    hp_aim_x BLOB,
    hp_aim_y BLOB,
    hp_aim_z BLOB,
    hp_auto_acquire INTEGER,
    hp_enabled INTEGER,
    hp_triggered INTEGER,
    hp_charge BLOB,
    hp_cooldown_remaining BLOB,
    hp_ammo INTEGER,
    PRIMARY KEY (save_id, numeric_sector_id, npc_ordinal, is_stowed, module_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id, npc_ordinal)
        REFERENCES inactive_sector_npcs(save_id, numeric_sector_id, npc_ordinal)
);
INSERT INTO inactive_sector_npc_modules VALUES('save.pre-weapons',2,0,0,0,0,1,'standard_engine','internal',0,X'0000a042',1,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO inactive_sector_npc_modules VALUES('save.pre-weapons',2,0,0,1,1,2,'standard_generator','internal',1,X'00002042',1,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO inactive_sector_npc_modules VALUES('save.pre-weapons',2,0,0,2,2,3,'standard_capacitor','internal',2,X'0000f041',1,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO inactive_sector_npc_modules VALUES('save.pre-weapons',2,0,0,3,3,4,'standard_cargo','internal',3,X'0000a041',1,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO inactive_sector_npc_modules VALUES('save.pre-weapons',2,0,0,4,4,5,'fixed_pulse_module','hardpoint',0,X'0000c841',0,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO inactive_sector_npc_modules VALUES('save.pre-weapons',2,0,0,5,5,6,'turret_pulse_module','hardpoint',2,X'00000c42',0,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
CREATE TABLE inactive_sector_npc_hardpoints (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    hardpoint_ordinal INTEGER NOT NULL,
    definition_index INTEGER NOT NULL,
    module_instance_id INTEGER,
    aim_x BLOB NOT NULL,
    aim_y BLOB NOT NULL,
    aim_z BLOB NOT NULL,
    auto_acquire INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    triggered INTEGER NOT NULL,
    charge BLOB NOT NULL,
    cooldown_remaining BLOB NOT NULL,
    ammo INTEGER NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, npc_ordinal, hardpoint_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id, npc_ordinal)
        REFERENCES inactive_sector_npcs(save_id, numeric_sector_id, npc_ordinal)
);
INSERT INTO inactive_sector_npc_hardpoints VALUES('save.pre-weapons',2,0,0,0,5,X'00000000',X'00000000',X'000080bf',0,0,0,X'00000000',X'00000000',120);
INSERT INTO inactive_sector_npc_hardpoints VALUES('save.pre-weapons',2,0,1,1,NULL,X'00000000',X'00000000',X'000080bf',0,0,0,X'00000000',X'00000000',0);
INSERT INTO inactive_sector_npc_hardpoints VALUES('save.pre-weapons',2,0,2,2,6,X'00000000',X'00000000',X'000080bf',0,0,0,X'00000000',X'00000000',80);
CREATE TABLE inactive_sector_asteroids (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    asteroid_id INTEGER NOT NULL,
    pos_x BLOB NOT NULL,
    pos_y BLOB NOT NULL,
    pos_z BLOB NOT NULL,
    radius BLOB NOT NULL,
    ore_remaining BLOB NOT NULL,
    ore_max BLOB NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, asteroid_id),
    FOREIGN KEY (save_id, numeric_sector_id)
        REFERENCES inactive_sector_state(save_id, numeric_sector_id)
);
CREATE TABLE sector_asteroids (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    asteroid_id INTEGER NOT NULL,
    pos_x BLOB NOT NULL,
    pos_y BLOB NOT NULL,
    pos_z BLOB NOT NULL,
    radius BLOB NOT NULL,
    ore_remaining BLOB NOT NULL,
    ore_max BLOB NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, asteroid_id)
);
INSERT INTO sector_asteroids VALUES('save.pre-weapons',0,0,X'00002042',X'00002041',X'000020c1',X'00000842',X'00409c45',X'00409c45');
CREATE TABLE npc_miner_state (
    entity_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    home_sector INTEGER NOT NULL,
    sell_sector INTEGER NOT NULL,
    asteroid_id INTEGER NOT NULL,
    phase INTEGER NOT NULL,
    mining_range BLOB NOT NULL,
    standoff_distance BLOB NOT NULL,
    arrival_radius BLOB NOT NULL,
    speed BLOB NOT NULL,
    full_threshold BLOB NOT NULL,
    charge_seconds BLOB NOT NULL,
    pulse_seconds BLOB NOT NULL,
    yield_per_pulse BLOB NOT NULL,
    ore_buffer BLOB NOT NULL
);
INSERT INTO npc_miner_state VALUES('ship.npc.2',0,1,0,0,X'00002043',X'0000c842',X'00006041',X'00000c43',X'6666663f',X'0000a040',X'3333b33e',X'00004040',X'00000000');
CREATE TABLE inactive_sector_cargo_stacks (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    owner_kind TEXT NOT NULL,
    owner_ordinal INTEGER NOT NULL,
    stack_ordinal INTEGER NOT NULL,
    cargo_id TEXT NOT NULL,
    quantity BLOB NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, owner_kind, owner_ordinal, stack_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id)
        REFERENCES inactive_sector_state(save_id, numeric_sector_id)
);
INSERT INTO inactive_sector_cargo_stacks VALUES('save.pre-weapons',2,'station',0,0,'ore',X'0000a041');
INSERT INTO inactive_sector_cargo_stacks VALUES('save.pre-weapons',2,'station',0,1,'food',X'00000041');
INSERT INTO inactive_sector_cargo_stacks VALUES('save.pre-weapons',2,'station',0,2,'alloy',X'00008040');
INSERT INTO inactive_sector_cargo_stacks VALUES('save.pre-weapons',2,'station',1,0,'ore',X'0000a041');
INSERT INTO inactive_sector_cargo_stacks VALUES('save.pre-weapons',2,'station',1,1,'food',X'00000041');
INSERT INTO inactive_sector_cargo_stacks VALUES('save.pre-weapons',2,'station',1,2,'alloy',X'00008040');
CREATE TABLE ship_motion_state (
    ship_id TEXT PRIMARY KEY,
    thrusters BLOB,
    main_drive_off INTEGER NOT NULL,
    escape_pod INTEGER NOT NULL,
    drift_ticks INTEGER
);
CREATE TABLE ship_container_state (
    ship_id TEXT PRIMARY KEY,
    sector INTEGER NOT NULL,
    recall INTEGER NOT NULL,
    units TEXT NOT NULL
);
CREATE TABLE ship_salvage_state (
    ship_id TEXT PRIMARY KEY,
    sector INTEGER NOT NULL,
    own INTEGER NOT NULL,
    recall INTEGER NOT NULL,
    mounted INTEGER,
    unit TEXT NOT NULL
);
CREATE TABLE ship_roll_state (
    ship_id TEXT PRIMARY KEY,
    roll INTEGER NOT NULL
);
CREATE TABLE ship_dock_state (
    ship_id TEXT PRIMARY KEY,
    sites TEXT NOT NULL
);
CREATE TABLE ship_coupling_state (
    ship_id TEXT PRIMARY KEY,
    partner_id TEXT NOT NULL,
    phase INTEGER NOT NULL,
    airlock INTEGER NOT NULL,
    seconds INTEGER NOT NULL,
    speed INTEGER NOT NULL
);
CREATE TABLE ship_equipment_state (
    ship_id TEXT PRIMARY KEY,
    utility TEXT NOT NULL,
    decoys INTEGER NOT NULL,
    decoy_cooldown INTEGER NOT NULL,
    reload_progress INTEGER NOT NULL
);
INSERT INTO ship_equipment_state VALUES('ship.player','-',24,0,0);
INSERT INTO ship_equipment_state VALUES('ship.npc.active','-',24,0,0);
INSERT INTO ship_equipment_state VALUES('ship.npc.inactive','-',24,0,0);
INSERT INTO ship_equipment_state VALUES('ship.npc.2','',32,0,0);
CREATE TABLE freight_containers (
    container_id INTEGER PRIMARY KEY,
    sector INTEGER NOT NULL,
    large INTEGER NOT NULL,
    towed_by TEXT,
    mounted INTEGER NOT NULL,
    stored_sector INTEGER,
    stored_npc INTEGER,
    unit TEXT NOT NULL
);
INSERT INTO freight_containers VALUES(3,0,0,'ship.npc.active',1,NULL,NULL,'0,1,0,0,0,0,1056964607,1109183693,1125023744,0,0');
INSERT INTO freight_containers VALUES(4,0,0,'ship.npc.active',1,NULL,NULL,'1,1,0,0,0,0,1056964607,1109183693,1124696064,0,0');
INSERT INTO freight_containers VALUES(5,0,0,'ship.npc.inactive',1,NULL,NULL,'0,1,0,0,0,0,1135951872,3265370522,3277619200,0,0');
INSERT INTO freight_containers VALUES(6,0,0,'ship.npc.inactive',1,NULL,NULL,'1,1,0,0,0,0,1135788032,3265370522,3277619200,0,0');
INSERT INTO freight_containers VALUES(7,0,0,'ship.player',1,NULL,NULL,'0,1,0,0,0,0,3274964992,3214095155,1124925440,0,0');
INSERT INTO freight_containers VALUES(8,0,0,'ship.npc.2',1,NULL,NULL,'0,1,0,0,0,0,1109393408,1086324736,1118568448,0,0');
INSERT INTO freight_containers VALUES(9,0,0,'ship.npc.2',1,NULL,NULL,'1,1,0,0,0,0,1109393408,1086324736,1120141312,0,0');
INSERT INTO freight_containers VALUES(10,0,0,NULL,0,NULL,NULL,'0,1,0,0,0,0,3278569472,3242196992,1121714176,0,0');
INSERT INTO freight_containers VALUES(11,0,1,NULL,0,NULL,NULL,'0,1,0,0,0,0,3271163904,3244294144,1119092736,0,0');
INSERT INTO freight_containers VALUES(12,0,0,NULL,1,2,0,'0,1,0,0,0,0,3204448255,1100585370,3223322624,0,0');
INSERT INTO freight_containers VALUES(13,0,0,NULL,1,2,0,'1,1,0,0,0,0,3204448255,1100585370,1075838976,0,0');
CREATE TABLE freight_container_cargo (
    container_id INTEGER NOT NULL,
    ordinal INTEGER NOT NULL,
    cargo_id TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    PRIMARY KEY (container_id, ordinal),
    FOREIGN KEY (container_id) REFERENCES freight_containers(container_id) ON DELETE CASCADE
);
INSERT INTO freight_container_cargo VALUES(10,0,'food',1106247680);
INSERT INTO freight_container_cargo VALUES(11,0,'ore',1109393408);
CREATE TABLE freight_terminal_state (
    container_id INTEGER PRIMARY KEY,
    state INTEGER NOT NULL,
    station INTEGER NOT NULL,
    cell INTEGER NOT NULL,
    quarter INTEGER NOT NULL,
    to_ship TEXT
);
CREATE TABLE terminal_stock (
    sector INTEGER NOT NULL,
    station INTEGER NOT NULL,
    ordinal INTEGER NOT NULL,
    cargo_id TEXT NOT NULL,
    quantity INTEGER NOT NULL,
    PRIMARY KEY(sector, station, ordinal)
);
CREATE TABLE installation_state (
    sector INTEGER NOT NULL,
    station INTEGER NOT NULL,
    x INTEGER NOT NULL,
    y INTEGER NOT NULL,
    z INTEGER NOT NULL,
    yaw INTEGER NOT NULL,
    hull INTEGER NOT NULL,
    turrets BLOB NOT NULL,
    PRIMARY KEY(sector, station, x, y, z)
);
CREATE TABLE installation_grievance (
    sector INTEGER NOT NULL,
    station INTEGER NOT NULL,
    x INTEGER NOT NULL,
    y INTEGER NOT NULL,
    z INTEGER NOT NULL,
    ship_id TEXT NOT NULL,
    seconds INTEGER NOT NULL,
    PRIMARY KEY(sector, station, x, y, z, ship_id)
);
CREATE UNIQUE INDEX ships_one_sector_player
    ON ships(sector_id)
    WHERE is_sector_player = 1;
CREATE UNIQUE INDEX weapon_runtime_one_current_mount
    ON weapon_runtime(owner_entity_id, state_scope, slot_id, slot_ordinal)
    WHERE state_scope = 'current';
CREATE UNIQUE INDEX command_queue_idempotency
    ON command_queue(world_id, shard_id, issuer_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;
CREATE UNIQUE INDEX fleet_one_active_membership
    ON fleet_memberships(ship_id)
    WHERE leave_tick IS NULL;
CREATE UNIQUE INDEX sector_hq_one_current
    ON sector_hq_policies(sector_id)
    WHERE is_current = 1;
CREATE UNIQUE INDEX faction_hq_one_current
    ON faction_hq_policies(faction_id)
    WHERE is_current = 1;
COMMIT;
PRAGMA user_version=1;
