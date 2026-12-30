PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE persistence_migrations (
    version INTEGER PRIMARY KEY,
    migration_id TEXT NOT NULL UNIQUE,
    schema_hash TEXT NOT NULL
);
INSERT INTO persistence_migrations VALUES(1,'0001_er_foundation','3079eaccc8771400712787e86eceea7306faaa05f21ba35c73a679867197e658');
CREATE TABLE persistence_table_status (
    table_name TEXT PRIMARY KEY,
    implementation_status TEXT NOT NULL,
    evidence TEXT NOT NULL
);
INSERT INTO persistence_table_status VALUES('resources','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('module_definitions','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('weapon_definitions','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('flight_profiles','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('engine_profiles','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('ship_classes','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('ship_variants','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('slots','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('slot_compatibility','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('default_loadouts','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('default_loadout_entries','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('recipes','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('recipe_stacks','implemented_m2_content','Seeded from current navpoint_simulation static M2 definitions');
INSERT INTO persistence_table_status VALUES('deposit_types','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('mining_module_yields','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('station_type_definitions','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('faction_definitions','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_class_definitions','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_link_types','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('gate_link_type_compatibility','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('formation_definitions','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('research_definitions','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('research_links','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('content_package_manifest','implemented_metadata','Pinned package identity and SHA-256; not concept content');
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
INSERT INTO resources VALUES('ore','navpoint-m2',1,'navpoint-m2-sqlite','Ore',X'00000040',X'00008040',X'0000803f',NULL,NULL,NULL);
INSERT INTO resources VALUES('food','navpoint-m2',1,'navpoint-m2-sqlite','Food',X'0000803f',X'0000803f',X'0000803f',NULL,NULL,NULL);
INSERT INTO resources VALUES('alloy','navpoint-m2',1,'navpoint-m2-sqlite','Alloy',X'0000c03f',X'00004040',X'0000803f',NULL,NULL,NULL);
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
INSERT INTO module_definitions VALUES('standard_engine','navpoint-m2',1,'navpoint-m2-sqlite','engine','medium',X'0000f042',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',0,0,X'',1,0,1,NULL);
INSERT INTO module_definitions VALUES('standard_generator','navpoint-m2',1,'navpoint-m2-sqlite','generator','medium',X'0000a042',X'00002042',X'00000000',X'00007042',X'00000000',X'00000000',X'00000000',3,1,X'',1,0,1,NULL);
INSERT INTO module_definitions VALUES('standard_capacitor','navpoint-m2',1,'navpoint-m2-sqlite','capacitor','medium',X'00007042',X'0000f041',X'00000000',X'00000000',X'0000f042',X'00000000',X'00000000',3,2,X'',1,0,0,NULL);
INSERT INTO module_definitions VALUES('standard_cargo','navpoint-m2',1,'navpoint-m2-sqlite','cargo','medium',X'00002042',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000c43',X'00000c43',3,3,X'',1,0,0,NULL);
INSERT INTO module_definitions VALUES('fixed_pulse_module','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00004842',X'0000c841',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,4,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'fixed_pulse');
INSERT INTO module_definitions VALUES('turret_pulse_module','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00008c42',X'00000c42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,5,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'turret_pulse');
INSERT INTO module_definitions VALUES('scout_engine','navpoint-m2',1,'navpoint-m2-sqlite','engine','small',X'0000b442',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',0,10,X'',1,0,1,NULL);
INSERT INTO module_definitions VALUES('scout_generator','navpoint-m2',1,'navpoint-m2-sqlite','generator','small',X'00007042',X'0000f041',X'00000000',X'00004842',X'00000000',X'00000000',X'00000000',3,11,X'',1,0,1,NULL);
INSERT INTO module_definitions VALUES('scout_capacitor','navpoint-m2',1,'navpoint-m2-sqlite','capacitor','small',X'00002042',X'0000a041',X'00000000',X'00000000',X'00002042',X'00000000',X'00000000',3,12,X'',1,0,0,NULL);
INSERT INTO module_definitions VALUES('scout_cargo','navpoint-m2',1,'navpoint-m2-sqlite','cargo','small',X'0000a041',X'00002041',X'00000000',X'00000000',X'00000000',X'00007042',X'00007042',3,13,X'',1,0,0,NULL);
INSERT INTO module_definitions VALUES('scout_fixed_pulse_module','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00002042',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,14,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'fixed_pulse');
INSERT INTO module_definitions VALUES('hauler_engine','navpoint-m2',1,'navpoint-m2-sqlite','engine','large',X'00003443',X'00000c43',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',0,20,X'',1,0,1,NULL);
INSERT INTO module_definitions VALUES('hauler_generator','navpoint-m2',1,'navpoint-m2-sqlite','generator','large',X'0000f042',X'0000a042',X'00000000',X'0000a042',X'00000000',X'00000000',X'00000000',3,21,X'',1,0,1,NULL);
INSERT INTO module_definitions VALUES('hauler_capacitor','navpoint-m2',1,'navpoint-m2-sqlite','capacitor','large',X'0000c842',X'00007042',X'00000000',X'00000000',X'00002043',X'00000000',X'00000000',3,22,X'',1,0,0,NULL);
INSERT INTO module_definitions VALUES('hauler_cargo','navpoint-m2',1,'navpoint-m2-sqlite','cargo','large',X'0000f042',X'0000a042',X'00000000',X'00000000',X'00000000',X'00009643',X'00009643',3,23,X'',1,0,0,NULL);
INSERT INTO module_definitions VALUES('repair_bay','navpoint-m2',1,'navpoint-m2-sqlite','repair','medium',X'0000b442',X'00002042',X'0000c041',X'00000000',X'00000000',X'00000000',X'00000000',2,30,X'',0,1,1,NULL);
INSERT INTO module_definitions VALUES('production_bay','navpoint-m2',1,'navpoint-m2-sqlite','production','large',X'00002043',X'00008c42',X'00000042',X'00000000',X'00000000',X'00000000',X'00000000',2,31,X'',0,1,1,NULL);
INSERT INTO module_definitions VALUES('station_defense','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000dc42',X'00004842',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,32,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'turret_pulse');
INSERT INTO module_definitions VALUES('miner_engine','navpoint-m2',1,'navpoint-m2-sqlite','engine','medium',X'00000243',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',0,40,X'',1,0,1,NULL);
INSERT INTO module_definitions VALUES('miner_generator','navpoint-m2',1,'navpoint-m2-sqlite','generator','large',X'0000dc42',X'00008c42',X'00000000',X'0000b442',X'00000000',X'00000000',X'00000000',3,41,X'',1,0,1,NULL);
INSERT INTO module_definitions VALUES('miner_capacitor','navpoint-m2',1,'navpoint-m2-sqlite','capacitor','medium',X'0000a042',X'00004842',X'00000000',X'00000000',X'0000f042',X'00000000',X'00000000',3,42,X'',1,0,0,NULL);
INSERT INTO module_definitions VALUES('miner_cargo','navpoint-m2',1,'navpoint-m2-sqlite','cargo','large',X'0000c842',X'00008c42',X'00000000',X'00000000',X'00000000',X'0000a041',X'00002042',3,43,X'',1,0,0,NULL);
INSERT INTO module_definitions VALUES('mining_laser','navpoint-m2',1,'navpoint-m2-sqlite','utility','medium',X'00002042',X'0000c841',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',3,44,X'000000077574696c697479',1,0,1,NULL);
INSERT INTO module_definitions VALUES('module.pulse_turret.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000f042',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,252,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'turret_pulse_m');
INSERT INTO module_definitions VALUES('module.pulse_turret.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00004843',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,253,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'turret_pulse_l');
INSERT INTO module_definitions VALUES('module.pulse_laser.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00003442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,100,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.base.m');
INSERT INTO module_definitions VALUES('module.pulse_laser.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,101,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.base.l');
INSERT INTO module_definitions VALUES('module.pulse_laser.rapid.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00004842',X'0000c841',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,102,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.rapid.s');
INSERT INTO module_definitions VALUES('module.pulse_laser.rapid.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00003442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,103,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.rapid.m');
INSERT INTO module_definitions VALUES('module.pulse_laser.rapid.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,104,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.rapid.l');
INSERT INTO module_definitions VALUES('module.pulse_laser.breaker.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00004842',X'0000c841',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,105,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.breaker.s');
INSERT INTO module_definitions VALUES('module.pulse_laser.breaker.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00003442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,106,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.breaker.m');
INSERT INTO module_definitions VALUES('module.pulse_laser.breaker.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,107,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.breaker.l');
INSERT INTO module_definitions VALUES('module.pulse_laser.long.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00004842',X'0000c841',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,108,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.long.s');
INSERT INTO module_definitions VALUES('module.pulse_laser.long.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00003442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,109,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.long.m');
INSERT INTO module_definitions VALUES('module.pulse_laser.long.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,110,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.pulse_laser.long.l');
INSERT INTO module_definitions VALUES('module.pulse_turret.rapid.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00008c42',X'00000c42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,111,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.rapid.s');
INSERT INTO module_definitions VALUES('module.pulse_turret.rapid.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000f042',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,112,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.rapid.m');
INSERT INTO module_definitions VALUES('module.pulse_turret.rapid.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00004843',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,113,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.rapid.l');
INSERT INTO module_definitions VALUES('module.pulse_turret.breaker.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00008c42',X'00000c42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,114,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.breaker.s');
INSERT INTO module_definitions VALUES('module.pulse_turret.breaker.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000f042',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,115,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.breaker.m');
INSERT INTO module_definitions VALUES('module.pulse_turret.breaker.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00004843',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,116,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.breaker.l');
INSERT INTO module_definitions VALUES('module.pulse_turret.long.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00008c42',X'00000c42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,117,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.long.s');
INSERT INTO module_definitions VALUES('module.pulse_turret.long.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000f042',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,118,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.long.m');
INSERT INTO module_definitions VALUES('module.pulse_turret.long.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00004843',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,119,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.pulse_turret.long.l');
INSERT INTO module_definitions VALUES('module.heavy_laser.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00008c42',X'0000f041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,120,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.base.s');
INSERT INTO module_definitions VALUES('module.heavy_laser.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00000c43',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,121,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.base.m');
INSERT INTO module_definitions VALUES('module.heavy_laser.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00007043',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,122,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.base.l');
INSERT INTO module_definitions VALUES('module.heavy_laser.lance.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00008c42',X'0000f041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,123,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.lance.s');
INSERT INTO module_definitions VALUES('module.heavy_laser.lance.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00000c43',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,124,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.lance.m');
INSERT INTO module_definitions VALUES('module.heavy_laser.lance.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00007043',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,125,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.lance.l');
INSERT INTO module_definitions VALUES('module.heavy_laser.cutter.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00008c42',X'0000f041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,126,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.cutter.s');
INSERT INTO module_definitions VALUES('module.heavy_laser.cutter.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00000c43',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,127,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.cutter.m');
INSERT INTO module_definitions VALUES('module.heavy_laser.cutter.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00007043',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,128,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.cutter.l');
INSERT INTO module_definitions VALUES('module.heavy_laser.overload.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00008c42',X'0000f041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,129,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.overload.s');
INSERT INTO module_definitions VALUES('module.heavy_laser.overload.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00000c43',X'00007042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,130,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.overload.m');
INSERT INTO module_definitions VALUES('module.heavy_laser.overload.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00007043',X'0000c842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,131,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.heavy_laser.overload.l');
INSERT INTO module_definitions VALUES('module.autocannon.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00004842',X'0000c841',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,132,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.base.s');
INSERT INTO module_definitions VALUES('module.autocannon.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000c842',X'00004842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,133,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.base.m');
INSERT INTO module_definitions VALUES('module.autocannon.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002a43',X'0000aa42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,134,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.base.l');
INSERT INTO module_definitions VALUES('module.autocannon.storm.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00004842',X'0000c841',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,135,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.storm.s');
INSERT INTO module_definitions VALUES('module.autocannon.storm.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000c842',X'00004842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,136,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.storm.m');
INSERT INTO module_definitions VALUES('module.autocannon.storm.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002a43',X'0000aa42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,137,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.storm.l');
INSERT INTO module_definitions VALUES('module.autocannon.precision.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00004842',X'0000c841',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,138,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.precision.s');
INSERT INTO module_definitions VALUES('module.autocannon.precision.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000c842',X'00004842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,139,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.precision.m');
INSERT INTO module_definitions VALUES('module.autocannon.precision.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002a43',X'0000aa42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,140,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.precision.l');
INSERT INTO module_definitions VALUES('module.autocannon.ap.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00004842',X'0000c841',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,141,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.ap.s');
INSERT INTO module_definitions VALUES('module.autocannon.ap.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000c842',X'00004842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,142,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.ap.m');
INSERT INTO module_definitions VALUES('module.autocannon.ap.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002a43',X'0000aa42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,143,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.autocannon.ap.l');
INSERT INTO module_definitions VALUES('module.autocannon_turret.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'0000a042',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,144,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.base.s');
INSERT INTO module_definitions VALUES('module.autocannon_turret.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00000243',X'00008242',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,145,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.base.m');
INSERT INTO module_definitions VALUES('module.autocannon_turret.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00005c43',X'0000dc42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,146,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.base.l');
INSERT INTO module_definitions VALUES('module.autocannon_turret.storm.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'0000a042',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,147,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.storm.s');
INSERT INTO module_definitions VALUES('module.autocannon_turret.storm.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00000243',X'00008242',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,148,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.storm.m');
INSERT INTO module_definitions VALUES('module.autocannon_turret.storm.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00005c43',X'0000dc42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,149,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.storm.l');
INSERT INTO module_definitions VALUES('module.autocannon_turret.precision.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'0000a042',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,150,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.precision.s');
INSERT INTO module_definitions VALUES('module.autocannon_turret.precision.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00000243',X'00008242',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,151,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.precision.m');
INSERT INTO module_definitions VALUES('module.autocannon_turret.precision.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00005c43',X'0000dc42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,152,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.precision.l');
INSERT INTO module_definitions VALUES('module.autocannon_turret.ap.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'0000a042',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,153,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.ap.s');
INSERT INTO module_definitions VALUES('module.autocannon_turret.ap.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00000243',X'00008242',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,154,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.ap.m');
INSERT INTO module_definitions VALUES('module.autocannon_turret.ap.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00005c43',X'0000dc42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,155,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.autocannon_turret.ap.l');
INSERT INTO module_definitions VALUES('module.railgun.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'0000c842',X'00003442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,156,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.base.s');
INSERT INTO module_definitions VALUES('module.railgun.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00003443',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,157,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.base.m');
INSERT INTO module_definitions VALUES('module.railgun.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'0000a043',X'00000c43',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,158,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.base.l');
INSERT INTO module_definitions VALUES('module.railgun.heavy.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'0000c842',X'00003442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,159,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.heavy.s');
INSERT INTO module_definitions VALUES('module.railgun.heavy.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00003443',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,160,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.heavy.m');
INSERT INTO module_definitions VALUES('module.railgun.heavy.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'0000a043',X'00000c43',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,161,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.heavy.l');
INSERT INTO module_definitions VALUES('module.railgun.penetrator.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'0000c842',X'00003442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,162,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.penetrator.s');
INSERT INTO module_definitions VALUES('module.railgun.penetrator.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00003443',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,163,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.penetrator.m');
INSERT INTO module_definitions VALUES('module.railgun.penetrator.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'0000a043',X'00000c43',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,164,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.penetrator.l');
INSERT INTO module_definitions VALUES('module.railgun.fastload.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'0000c842',X'00003442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,165,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.fastload.s');
INSERT INTO module_definitions VALUES('module.railgun.fastload.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00003443',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,166,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.fastload.m');
INSERT INTO module_definitions VALUES('module.railgun.fastload.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'0000a043',X'00000c43',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,167,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.railgun.fastload.l');
INSERT INTO module_definitions VALUES('module.swarm.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00003442',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,168,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.swarm.base.s');
INSERT INTO module_definitions VALUES('module.swarm.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,169,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.swarm.base.m');
INSERT INTO module_definitions VALUES('module.swarm.hunter.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00003442',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,170,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.swarm.hunter.s');
INSERT INTO module_definitions VALUES('module.swarm.hunter.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,171,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.swarm.hunter.m');
INSERT INTO module_definitions VALUES('module.swarm.area.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00003442',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,172,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.swarm.area.s');
INSERT INTO module_definitions VALUES('module.swarm.area.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,173,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.swarm.area.m');
INSERT INTO module_definitions VALUES('module.swarm.dense.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00003442',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,174,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.swarm.dense.s');
INSERT INTO module_definitions VALUES('module.swarm.dense.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,175,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.swarm.dense.m');
INSERT INTO module_definitions VALUES('module.missile.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00003442',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,176,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.base.s');
INSERT INTO module_definitions VALUES('module.missile.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,177,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.base.m');
INSERT INTO module_definitions VALUES('module.missile.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'00008c42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,178,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.base.l');
INSERT INTO module_definitions VALUES('module.missile.tracker.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00003442',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,179,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.tracker.s');
INSERT INTO module_definitions VALUES('module.missile.tracker.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,180,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.tracker.m');
INSERT INTO module_definitions VALUES('module.missile.tracker.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'00008c42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,181,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.tracker.l');
INSERT INTO module_definitions VALUES('module.missile.breaker.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00003442',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,182,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.breaker.s');
INSERT INTO module_definitions VALUES('module.missile.breaker.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,183,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.breaker.m');
INSERT INTO module_definitions VALUES('module.missile.breaker.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'00008c42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,184,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.breaker.l');
INSERT INTO module_definitions VALUES('module.missile.hardened.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00003442',X'0000a041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,185,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.hardened.s');
INSERT INTO module_definitions VALUES('module.missile.hardened.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,186,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.hardened.m');
INSERT INTO module_definitions VALUES('module.missile.hardened.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'00008c42',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,187,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.missile.hardened.l');
INSERT INTO module_definitions VALUES('module.torpedo.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00004843',X'0000b442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,188,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.torpedo.base.l');
INSERT INTO module_definitions VALUES('module.torpedo.siege.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00004843',X'0000b442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,189,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.torpedo.siege.l');
INSERT INTO module_definitions VALUES('module.torpedo.emp.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00004843',X'0000b442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,190,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.torpedo.emp.l');
INSERT INTO module_definitions VALUES('module.torpedo.light.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00004843',X'0000b442',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,191,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.torpedo.light.l');
INSERT INTO module_definitions VALUES('module.mine.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00007042',X'0000f041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,192,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.base.s');
INSERT INTO module_definitions VALUES('module.mine.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000dc42',X'00004842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,193,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.base.m');
INSERT INTO module_definitions VALUES('module.mine.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00003443',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,194,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.base.l');
INSERT INTO module_definitions VALUES('module.mine.proximity.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00007042',X'0000f041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,195,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.proximity.s');
INSERT INTO module_definitions VALUES('module.mine.proximity.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000dc42',X'00004842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,196,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.proximity.m');
INSERT INTO module_definitions VALUES('module.mine.proximity.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00003443',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,197,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.proximity.l');
INSERT INTO module_definitions VALUES('module.mine.lure.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00007042',X'0000f041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,198,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.lure.s');
INSERT INTO module_definitions VALUES('module.mine.lure.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000dc42',X'00004842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,199,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.lure.m');
INSERT INTO module_definitions VALUES('module.mine.lure.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00003443',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,200,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.lure.l');
INSERT INTO module_definitions VALUES('module.mine.sticky.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00007042',X'0000f041',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,201,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.sticky.s');
INSERT INTO module_definitions VALUES('module.mine.sticky.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000dc42',X'00004842',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,202,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.sticky.m');
INSERT INTO module_definitions VALUES('module.mine.sticky.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00003443',X'0000a042',X'00000000',X'00000000',X'00000000',X'00000000',X'00000000',1,203,X'0000000d66697865645f666f72776172640000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mine.sticky.l');
INSERT INTO module_definitions VALUES('module.point_defense.base.s','navpoint-m2',1,'navpoint-m2-sqlite','defense','small',X'00002042',X'0000a041',X'00000040',X'00000000',X'00000000',X'00000000',X'00000000',1,204,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.base.s');
INSERT INTO module_definitions VALUES('module.point_defense.base.m','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000a042',X'00002042',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,205,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.base.m');
INSERT INTO module_definitions VALUES('module.point_defense.base.l','navpoint-m2',1,'navpoint-m2-sqlite','defense','large',X'00001643',X'00009642',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,206,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.base.l');
INSERT INTO module_definitions VALUES('module.point_defense.laser.s','navpoint-m2',1,'navpoint-m2-sqlite','defense','small',X'00002042',X'0000a041',X'00000040',X'00000000',X'00000000',X'00000000',X'00000000',1,207,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.laser.s');
INSERT INTO module_definitions VALUES('module.point_defense.laser.m','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000a042',X'00002042',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,208,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.laser.m');
INSERT INTO module_definitions VALUES('module.point_defense.laser.l','navpoint-m2',1,'navpoint-m2-sqlite','defense','large',X'00001643',X'00009642',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,209,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.laser.l');
INSERT INTO module_definitions VALUES('module.point_defense.flak.s','navpoint-m2',1,'navpoint-m2-sqlite','defense','small',X'00002042',X'0000a041',X'00000040',X'00000000',X'00000000',X'00000000',X'00000000',1,210,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.flak.s');
INSERT INTO module_definitions VALUES('module.point_defense.flak.m','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000a042',X'00002042',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,211,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.flak.m');
INSERT INTO module_definitions VALUES('module.point_defense.flak.l','navpoint-m2',1,'navpoint-m2-sqlite','defense','large',X'00001643',X'00009642',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,212,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.flak.l');
INSERT INTO module_definitions VALUES('module.point_defense.close.s','navpoint-m2',1,'navpoint-m2-sqlite','defense','small',X'00002042',X'0000a041',X'00000040',X'00000000',X'00000000',X'00000000',X'00000000',1,213,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.close.s');
INSERT INTO module_definitions VALUES('module.point_defense.close.m','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000a042',X'00002042',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,214,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.close.m');
INSERT INTO module_definitions VALUES('module.point_defense.close.l','navpoint-m2',1,'navpoint-m2-sqlite','defense','large',X'00001643',X'00009642',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,215,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.point_defense.close.l');
INSERT INTO module_definitions VALUES('module.defense_pulse.base.s','navpoint-m2',1,'navpoint-m2-sqlite','defense','small',X'00008c42',X'00000c42',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,216,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.base.s');
INSERT INTO module_definitions VALUES('module.defense_pulse.base.m','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000dc42',X'00004842',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,217,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.base.m');
INSERT INTO module_definitions VALUES('module.defense_pulse.base.l','navpoint-m2',1,'navpoint-m2-sqlite','defense','large',X'00003443',X'0000a042',X'0000c041',X'00000000',X'00000000',X'00000000',X'00000000',1,218,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.base.l');
INSERT INTO module_definitions VALUES('module.defense_pulse.sentry.s','navpoint-m2',1,'navpoint-m2-sqlite','defense','small',X'00008c42',X'00000c42',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,219,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.sentry.s');
INSERT INTO module_definitions VALUES('module.defense_pulse.sentry.m','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000dc42',X'00004842',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,220,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.sentry.m');
INSERT INTO module_definitions VALUES('module.defense_pulse.sentry.l','navpoint-m2',1,'navpoint-m2-sqlite','defense','large',X'00003443',X'0000a042',X'0000c041',X'00000000',X'00000000',X'00000000',X'00000000',1,221,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.sentry.l');
INSERT INTO module_definitions VALUES('module.defense_pulse.bulwark.s','navpoint-m2',1,'navpoint-m2-sqlite','defense','small',X'00008c42',X'00000c42',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,222,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.bulwark.s');
INSERT INTO module_definitions VALUES('module.defense_pulse.bulwark.m','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000dc42',X'00004842',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,223,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.bulwark.m');
INSERT INTO module_definitions VALUES('module.defense_pulse.bulwark.l','navpoint-m2',1,'navpoint-m2-sqlite','defense','large',X'00003443',X'0000a042',X'0000c041',X'00000000',X'00000000',X'00000000',X'00000000',1,224,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.bulwark.l');
INSERT INTO module_definitions VALUES('module.defense_pulse.stunner.s','navpoint-m2',1,'navpoint-m2-sqlite','defense','small',X'00008c42',X'00000c42',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,225,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.stunner.s');
INSERT INTO module_definitions VALUES('module.defense_pulse.stunner.m','navpoint-m2',1,'navpoint-m2-sqlite','defense','medium',X'0000dc42',X'00004842',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,226,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.stunner.m');
INSERT INTO module_definitions VALUES('module.defense_pulse.stunner.l','navpoint-m2',1,'navpoint-m2-sqlite','defense','large',X'00003443',X'0000a042',X'0000c041',X'00000000',X'00000000',X'00000000',X'00000000',1,227,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.defense_pulse.stunner.l');
INSERT INTO module_definitions VALUES('module.mining_beam.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00000c42',X'00007041',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,228,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.base.s');
INSERT INTO module_definitions VALUES('module.mining_beam.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00008c42',X'0000f041',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,229,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.base.m');
INSERT INTO module_definitions VALUES('module.mining_beam.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00000c43',X'00007042',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,230,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.base.l');
INSERT INTO module_definitions VALUES('module.mining_beam.blast.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00000c42',X'00007041',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,231,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.blast.s');
INSERT INTO module_definitions VALUES('module.mining_beam.blast.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00008c42',X'0000f041',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,232,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.blast.m');
INSERT INTO module_definitions VALUES('module.mining_beam.blast.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00000c43',X'00007042',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,233,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.blast.l');
INSERT INTO module_definitions VALUES('module.mining_beam.fine.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00000c42',X'00007041',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,234,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.fine.s');
INSERT INTO module_definitions VALUES('module.mining_beam.fine.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00008c42',X'0000f041',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,235,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.fine.m');
INSERT INTO module_definitions VALUES('module.mining_beam.fine.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00000c43',X'00007042',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,236,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.fine.l');
INSERT INTO module_definitions VALUES('module.mining_beam.wide.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00000c42',X'00007041',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,237,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.wide.s');
INSERT INTO module_definitions VALUES('module.mining_beam.wide.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'00008c42',X'0000f041',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,238,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.wide.m');
INSERT INTO module_definitions VALUES('module.mining_beam.wide.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00000c43',X'00007042',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,239,X'0000000d66697865645f666f72776172640000000865787465726e616c',0,0,1,'weapon.mining_beam.wide.l');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.base.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00005c42',X'0000c841',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,240,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.base.s');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.base.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,241,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.base.m');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.base.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'00008c42',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,242,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.base.l');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.blast.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00005c42',X'0000c841',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,243,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.blast.s');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.blast.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,244,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.blast.m');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.blast.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'00008c42',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,245,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.blast.l');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.fine.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00005c42',X'0000c841',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,246,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.fine.s');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.fine.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,247,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.fine.m');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.fine.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'00008c42',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,248,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.fine.l');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.wide.s','navpoint-m2',1,'navpoint-m2-sqlite','weapon','small',X'00005c42',X'0000c841',X'00008040',X'00000000',X'00000000',X'00000000',X'00000000',1,249,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.wide.s');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.wide.m','navpoint-m2',1,'navpoint-m2-sqlite','weapon','medium',X'0000b442',X'00002042',X'00000041',X'00000000',X'00000000',X'00000000',X'00000000',1,250,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.wide.m');
INSERT INTO module_definitions VALUES('module.mining_beam_turret.wide.l','navpoint-m2',1,'navpoint-m2-sqlite','weapon','large',X'00002043',X'00008c42',X'00008041',X'00000000',X'00000000',X'00000000',X'00000000',1,251,X'0000000865787465726e616c0000000f726f746174696e675f747572726574',0,0,1,'weapon.mining_beam_turret.wide.l');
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
INSERT INTO weapon_definitions VALUES('fixed_pulse','navpoint-m2',1,'navpoint-m2-sqlite',X'0000403f',X'3333b33e',0,X'00004041',0,X'00000041',X'00000000');
INSERT INTO weapon_definitions VALUES('turret_pulse','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'00009041',1,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('turret_pulse_m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000a03f',X'9a99193f',0,X'00000042',1,X'0000b041',X'00000000');
INSERT INTO weapon_definitions VALUES('turret_pulse_l','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99b93f',X'3333333f',0,X'00005042',1,X'00001042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666663f',X'cdcccc3e',0,X'0000c041',0,X'00008041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'0000003f',0,X'00002042',0,X'0000e041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.rapid.s','navpoint-m2',1,'navpoint-m2-sqlite',X'6666e63e',X'3333b33e',0,X'0000e040',0,X'0000a040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.rapid.m','navpoint-m2',1,'navpoint-m2-sqlite',X'713d0a3f',X'cdcccc3e',0,X'00005041',0,X'00002041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.rapid.l','navpoint-m2',1,'navpoint-m2-sqlite',X'c3f5283f',X'0000003f',0,X'0000b041',0,X'00008841',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.breaker.s','navpoint-m2',1,'navpoint-m2-sqlite',X'6666863f',X'3333b33e',0,X'00007041',0,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.breaker.m','navpoint-m2',1,'navpoint-m2-sqlite',X'ae47a13f',X'cdcccc3e',0,X'0000f041',0,X'0000c041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.breaker.l','navpoint-m2',1,'navpoint-m2-sqlite',X'b81ec53f',X'0000003f',0,X'00004842',0,X'00002842',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.long.s','navpoint-m2',1,'navpoint-m2-sqlite',X'6666663f',X'3333b33e',0,X'00003041',0,X'00001041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.long.m','navpoint-m2',1,'navpoint-m2-sqlite',X'713d8a3f',X'cdcccc3e',0,X'0000b041',0,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_laser.long.l','navpoint-m2',1,'navpoint-m2-sqlite',X'c3f5a83f',X'0000003f',0,X'00001042',0,X'0000f841',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.rapid.s','navpoint-m2',1,'navpoint-m2-sqlite',X'c3f5283f',X'cdcc0c3f',0,X'00002041',1,X'0000e040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.rapid.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000403f',X'9a99193f',0,X'00009041',1,X'00005041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.rapid.l','navpoint-m2',1,'navpoint-m2-sqlite',X'52b85e3f',X'3333333f',0,X'0000e841',1,X'0000b041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.breaker.s','navpoint-m2',1,'navpoint-m2-sqlite',X'b81ec53f',X'cdcc0c3f',0,X'0000b841',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.breaker.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000e03f',X'9a99193f',0,X'00002042',1,X'00000442',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.breaker.l','navpoint-m2',1,'navpoint-m2-sqlite',X'85eb0140',X'3333333f',0,X'00008242',1,X'00005842',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.long.s','navpoint-m2',1,'navpoint-m2-sqlite',X'c3f5a83f',X'cdcc0c3f',0,X'00008041',1,X'00005041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.long.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000c03f',X'9a99193f',0,X'0000e841',1,X'0000c041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.pulse_turret.long.l','navpoint-m2',1,'navpoint-m2-sqlite',X'52b8de3f',X'3333333f',0,X'00003c42',1,X'00002042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'0000c03f',X'6666663f',0,X'00000c42',0,X'0000e041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000040',X'9a99993f',0,X'00008c42',0,X'00005c42',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'33333340',X'cdcccc3f',0,X'0000f042',0,X'0000b442',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.lance.s','navpoint-m2',1,'navpoint-m2-sqlite',X'0000c03f',X'6666663f',0,X'0000f041',0,X'0000e041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.lance.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000040',X'9a99993f',0,X'00007042',0,X'00005c42',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.lance.l','navpoint-m2',1,'navpoint-m2-sqlite',X'33333340',X'cdcccc3f',0,X'0000cc42',0,X'0000b442',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.cutter.s','navpoint-m2',1,'navpoint-m2-sqlite',X'0000c03f',X'6666663f',0,X'00002842',0,X'0000e041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.cutter.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000040',X'9a99993f',0,X'0000a842',0,X'00005c42',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.cutter.l','navpoint-m2',1,'navpoint-m2-sqlite',X'33333340',X'cdcccc3f',0,X'00001043',0,X'0000b442',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.overload.s','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99f93f',X'6666663f',0,X'00006042',0,X'00002842',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.overload.m','navpoint-m2',1,'navpoint-m2-sqlite',X'66662640',X'9a99993f',0,X'0000e042',0,X'0000a642',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.heavy_laser.overload.l','navpoint-m2',1,'navpoint-m2-sqlite',X'c3f56840',X'cdcccc3f',0,X'00004043',0,X'00000743',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'9a99193e',400,X'00004040',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'cdcc4c3e',300,X'0000c040',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'9a99993e',200,X'00003041',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.storm.s','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'ec51b83d',400,X'00000040',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.storm.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'8fc2f53d',300,X'00008040',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.storm.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'ec51383e',200,X'00000041',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.precision.s','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'713d8a3e',400,X'0000a040',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.precision.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'ec51b83e',300,X'00002041',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.precision.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'713d0a3f',200,X'00009041',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.ap.s','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'9a99193e',200,X'00004040',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.ap.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'cdcc4c3e',150,X'0000c040',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon.ap.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'9a99993e',100,X'00003041',0,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'9a99193e',400,X'66660640',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'cdcc4c3e',300,X'66668640',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'9a99993e',200,X'6666f640',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.storm.s','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'ec51b83d',400,X'3333b33f',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.storm.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'8fc2f53d',300,X'33333340',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.storm.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'ec51383e',200,X'3333b340',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.precision.s','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'713d8a3e',400,X'00006040',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.precision.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'ec51b83e',300,X'0000e040',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.precision.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'713d0a3f',200,X'9a994941',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.ap.s','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'9a99193e',200,X'66660640',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.ap.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'cdcc4c3e',150,X'66668640',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.autocannon_turret.ap.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00000000',X'9a99993e',100,X'6666f640',1,X'00000000',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'6666e63f',X'3333b33f',40,X'00005c42',0,X'0000a041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'9a991940',X'3333f33f',24,X'0000c842',0,X'00001042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc4c40',X'66662640',12,X'00003443',0,X'00007042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.heavy.s','navpoint-m2',1,'navpoint-m2-sqlite',X'713d0a40',X'3333b33f',40,X'00008a42',0,X'0000c041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.heavy.m','navpoint-m2',1,'navpoint-m2-sqlite',X'ec513840',X'3333f33f',24,X'0000fa42',0,X'00002c42',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.heavy.l','navpoint-m2',1,'navpoint-m2-sqlite',X'8fc27540',X'66662640',12,X'00006143',0,X'00009042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.penetrator.s','navpoint-m2',1,'navpoint-m2-sqlite',X'6666e63f',X'3333b33f',40,X'00003c42',0,X'0000a041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.penetrator.m','navpoint-m2',1,'navpoint-m2-sqlite',X'9a991940',X'3333f33f',24,X'0000aa42',0,X'00001042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.penetrator.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc4c40',X'66662640',12,X'00001943',0,X'00007042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.fastload.s','navpoint-m2',1,'navpoint-m2-sqlite',X'ae47a13f',X'48e17a3f',50,X'00001042',0,X'00006041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.fastload.m','navpoint-m2',1,'navpoint-m2-sqlite',X'3d0ad73f',X'713daa3f',30,X'00008242',0,X'0000c841',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.railgun.fastload.l','navpoint-m2',1,'navpoint-m2-sqlite',X'295c0f40',X'c3f5e83f',15,X'0000ea42',0,X'00002842',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.swarm.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99993f',X'cdcccc3f',10,X'00001042',1,X'00006041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.swarm.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'00000040',8,X'00008042',1,X'0000d041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.swarm.hunter.s','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99993f',X'cdcccc3f',10,X'0000e841',1,X'00006041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.swarm.hunter.m','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'00000040',8,X'00004c42',1,X'0000d041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.swarm.area.s','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99993f',X'cdcccc3f',10,X'0000c841',1,X'00006041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.swarm.area.m','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'00000040',8,X'00003442',1,X'0000d041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.swarm.dense.s','navpoint-m2',1,'navpoint-m2-sqlite',X'0000c03f',X'00000040',8,X'00003442',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.swarm.dense.m','navpoint-m2',1,'navpoint-m2-sqlite',X'00000040',X'00002040',6,X'0000a042',1,X'00000842',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'3333b33f',X'6666e63f',12,X'0000f041',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666e63f',X'cdcc0c40',8,X'00005c42',1,X'00000042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'9a991940',X'33333340',6,X'0000b442',1,X'00005042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.tracker.s','navpoint-m2',1,'navpoint-m2-sqlite',X'3333b33f',X'6666e63f',12,X'0000d041',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.tracker.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666e63f',X'cdcc0c40',8,X'00003c42',1,X'00000042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.tracker.l','navpoint-m2',1,'navpoint-m2-sqlite',X'9a991940',X'33333340',6,X'00009a42',1,X'00005042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.breaker.s','navpoint-m2',1,'navpoint-m2-sqlite',X'3333b33f',X'6666e63f',12,X'0000f041',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.breaker.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666e63f',X'cdcc0c40',8,X'00005c42',1,X'00000042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.breaker.l','navpoint-m2',1,'navpoint-m2-sqlite',X'9a991940',X'33333340',6,X'0000b442',1,X'00005042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.hardened.s','navpoint-m2',1,'navpoint-m2-sqlite',X'3333b33f',X'6666e63f',9,X'0000f041',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.hardened.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666e63f',X'cdcc0c40',6,X'00005c42',1,X'00000042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.missile.hardened.l','navpoint-m2',1,'navpoint-m2-sqlite',X'9a991940',X'33333340',5,X'0000b442',1,X'00005042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.torpedo.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00008040',X'0000c040',3,X'00008243',1,X'0000a042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.torpedo.siege.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00008040',X'0000c040',3,X'00008243',1,X'0000a042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.torpedo.emp.l','navpoint-m2',1,'navpoint-m2-sqlite',X'00008040',X'0000c040',3,X'00005042',1,X'0000a042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.torpedo.light.l','navpoint-m2',1,'navpoint-m2-sqlite',X'33333340',X'66668640',5,X'00001c43',1,X'00006042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'00000040',10,X'00002042',1,X'00002041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99993f',X'00002040',8,X'00008c42',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'00004040',6,X'0000f042',1,X'0000f041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.proximity.s','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'00000040',10,X'0000e041',1,X'00002041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.proximity.m','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99993f',X'00002040',8,X'00004442',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.proximity.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'00004040',6,X'0000a842',1,X'0000f041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.lure.s','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'00000040',5,X'00002042',1,X'00002041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.lure.m','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99993f',X'00002040',4,X'00008c42',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.lure.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'00004040',3,X'0000f042',1,X'0000f041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.sticky.s','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'00000040',10,X'0000c041',1,X'00002041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.sticky.m','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99993f',X'00002040',8,X'00002842',1,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mine.sticky.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'00004040',6,X'00009042',1,X'0000f041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'3333b33e',X'cdcc4c3e',160,X'00008040',1,X'00004040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000003f',X'295c8f3e',120,X'0000e040',1,X'0000a040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'3333333f',X'5c8fc23e',90,X'00004041',1,X'00000041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.laser.s','navpoint-m2',1,'navpoint-m2-sqlite',X'48e1fa3e',X'cdcc4c3e',0,X'00008040',1,X'00004040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.laser.m','navpoint-m2',1,'navpoint-m2-sqlite',X'3333333f',X'295c8f3e',0,X'0000e040',1,X'0000a040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.laser.l','navpoint-m2',1,'navpoint-m2-sqlite',X'48e17a3f',X'5c8fc23e',0,X'00004041',1,X'00000041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.flak.s','navpoint-m2',1,'navpoint-m2-sqlite',X'3333333f',X'cdcc4c3e',160,X'0000c040',1,X'0000a040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.flak.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'295c8f3e',120,X'00003041',1,X'00000041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.flak.l','navpoint-m2',1,'navpoint-m2-sqlite',X'3333b33f',X'5c8fc23e',90,X'00009041',1,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.close.s','navpoint-m2',1,'navpoint-m2-sqlite',X'3d0a573e',X'cdcc4c3e',160,X'00004040',1,X'00000040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.close.m','navpoint-m2',1,'navpoint-m2-sqlite',X'9a99993e',X'295c8f3e',120,X'0000c040',1,X'00008040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.point_defense.close.l','navpoint-m2',1,'navpoint-m2-sqlite',X'3d0ad73e',X'5c8fc23e',90,X'00002041',1,X'0000c040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'00009041',1,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'00009041',1,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'3333b33f',X'3333333f',0,X'00000042',1,X'0000a041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.sentry.s','navpoint-m2',1,'navpoint-m2-sqlite',X'b81e453f',X'cdcc0c3f',0,X'00005041',1,X'00000041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.sentry.m','navpoint-m2',1,'navpoint-m2-sqlite',X'b81e453f',X'cdcc0c3f',0,X'00005041',1,X'00000041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.sentry.l','navpoint-m2',1,'navpoint-m2-sqlite',X'48e17a3f',X'3333333f',0,X'0000b041',1,X'00006041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.bulwark.s','navpoint-m2',1,'navpoint-m2-sqlite',X'b81ec53f',X'cdcc0c3f',0,X'0000d841',1,X'00009841',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.bulwark.m','navpoint-m2',1,'navpoint-m2-sqlite',X'b81ec53f',X'cdcc0c3f',0,X'0000d841',1,X'00009841',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.bulwark.l','navpoint-m2',1,'navpoint-m2-sqlite',X'48e1fa3f',X'3333333f',0,X'00004042',1,X'00000042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.stunner.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'0000e040',1,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.stunner.m','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'0000e040',1,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.defense_pulse.stunner.l','navpoint-m2',1,'navpoint-m2-sqlite',X'3333b33f',X'3333333f',0,X'00005041',1,X'0000a041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc4c3f',X'cdcccc3e',0,X'0000c040',0,X'0000c040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'0000003f',0,X'00004041',0,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'6666a63f',X'3333333f',0,X'0000c041',0,X'0000c041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.blast.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc4c3f',X'cdcccc3e',0,X'0000c040',0,X'00001041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.blast.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'0000003f',0,X'00004041',0,X'00009041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.blast.l','navpoint-m2',1,'navpoint-m2-sqlite',X'6666a63f',X'3333333f',0,X'0000c041',0,X'00001042',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.fine.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc4c3f',X'cdcccc3e',0,X'0000a040',0,X'0000c040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.fine.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'0000003f',0,X'00001041',0,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.fine.l','navpoint-m2',1,'navpoint-m2-sqlite',X'6666a63f',X'3333333f',0,X'00009041',0,X'0000c041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.wide.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc4c3f',X'cdcccc3e',0,X'00008040',0,X'0000c040',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.wide.m','navpoint-m2',1,'navpoint-m2-sqlite',X'0000803f',X'0000003f',0,X'00000041',0,X'00004041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam.wide.l','navpoint-m2',1,'navpoint-m2-sqlite',X'6666a63f',X'3333333f',0,X'00008841',0,X'0000c041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.base.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'00000041',1,X'00001041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.base.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666a63f',X'6666263f',0,X'00008041',1,X'00008041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.base.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'9a99593f',0,X'00000042',1,X'0000f041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.blast.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'00000041',1,X'00006041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.blast.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666a63f',X'6666263f',0,X'00008041',1,X'0000c041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.blast.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'9a99593f',0,X'00000042',1,X'00003442',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.fine.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'0000c040',1,X'00001041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.fine.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666a63f',X'6666263f',0,X'00004041',1,X'00008041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.fine.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'9a99593f',0,X'0000c041',1,X'0000f041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.wide.s','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcc8c3f',X'cdcc0c3f',0,X'0000c040',1,X'00001041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.wide.m','navpoint-m2',1,'navpoint-m2-sqlite',X'6666a63f',X'6666263f',0,X'00003041',1,X'00008041',X'00000000');
INSERT INTO weapon_definitions VALUES('weapon.mining_beam_turret.wide.l','navpoint-m2',1,'navpoint-m2-sqlite',X'cdcccc3f',X'9a99593f',0,X'0000b041',1,X'0000f041',X'00000000');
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
INSERT INTO flight_profiles VALUES('standard','navpoint-m2',1,'navpoint-m2-sqlite',X'0000f043',X'0000a043',X'00002043',X'0000f043',X'00002040',X'6666e63f',X'9a99993f');
INSERT INTO flight_profiles VALUES('scout','navpoint-m2',1,'navpoint-m2-sqlite',X'00000c44',X'0000be43',X'00003443',X'00000244',X'66664640',X'66660640',X'0000a03f');
INSERT INTO flight_profiles VALUES('hauler','navpoint-m2',1,'navpoint-m2-sqlite',X'0000aa43',X'00007043',X'0000f042',X'0000b443',X'9a99d93f',X'9a99993f',X'0000803f');
INSERT INTO flight_profiles VALUES('miner','navpoint-m2',1,'navpoint-m2-sqlite',X'0000be43',X'00008243',X'00000c43',X'0000c843',X'3333f33f',X'6666a63f',X'6666863f');
CREATE TABLE engine_profiles (
    engine_profile_id TEXT PRIMARY KEY,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    idle_demand BLOB NOT NULL,
    thrust_demand BLOB NOT NULL,
    maneuver_demand BLOB NOT NULL
);
INSERT INTO engine_profiles VALUES('standard','navpoint-m2',1,'navpoint-m2-sqlite',X'0000c040',X'00004042',X'00009041');
INSERT INTO engine_profiles VALUES('scout','navpoint-m2',1,'navpoint-m2-sqlite',X'0000a040',X'00002042',X'00007041');
INSERT INTO engine_profiles VALUES('hauler','navpoint-m2',1,'navpoint-m2-sqlite',X'00000041',X'00007042',X'0000a041');
INSERT INTO engine_profiles VALUES('miner','navpoint-m2',1,'navpoint-m2-sqlite',X'0000e040',X'00004842',X'00009041');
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
INSERT INTO ship_classes VALUES('standard','navpoint-m2',1,'navpoint-m2-sqlite','Standard',X'0000fa43',X'00007a44',X'0080b144',X'00002043',X'00002043',X'0000f042',X'00007042','standard','standard');
INSERT INTO ship_classes VALUES('scout','navpoint-m2',1,'navpoint-m2-sqlite','Scout',X'0000a043',X'00002f44',X'00007f44',X'0000a042',X'0000a042',X'0000a042',X'00004842','scout','scout');
INSERT INTO ship_classes VALUES('hauler','navpoint-m2',1,'navpoint-m2-sqlite','Hauler',X'00006144',X'0000e144',X'00001145',X'0000fa43',X'0000fa43',X'00007043',X'0000a042','hauler','hauler');
INSERT INTO ship_classes VALUES('miner','navpoint-m2',1,'navpoint-m2-sqlite','Schürfer',X'00001b44',X'00009644',X'0000eb44',X'00002042',X'0000a042',X'0000f042',X'00007042','miner','miner');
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
INSERT INTO slots VALUES('standard_engine_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','standard','internal',0,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('standard_generator_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','standard','internal',1,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('standard_capacitor_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','standard','internal',2,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('standard_cargo_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','standard','internal',3,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('standard_utility_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','standard','internal',4,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('standard_fixed_forward','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','standard','hardpoint',0,X'00000000',X'000000bf',X'000068c1',X'00000000',X'00000000',X'000080bf','fixed_forward',X'00000000',X'0000fa43',X'b81e853e',X'ec51383e',X'00000000',X'00000000','fixed_pulse');
INSERT INTO slots VALUES('standard_external_fixed','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','standard','hardpoint',1,X'00005841',X'00000000',X'0000c040',X'00000000',X'00000000',X'000080bf','external',X'0000a040',X'0000e143',X'3333b33e',X'0000803e',X'00000000',X'00000000','fixed_pulse');
INSERT INTO slots VALUES('standard_rotating_turret','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','standard','hardpoint',2,X'00000000',X'00004040',X'3333b33f',X'00000000',X'00000000',X'000080bf','rotating_turret',X'00000040',X'0000c843',X'db0f4940',X'0000803f',X'0000c03f',X'295c0f3d','turret_pulse');
INSERT INTO slots VALUES('scout_engine_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','scout','internal',0,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('scout_generator_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','scout','internal',1,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('scout_capacitor_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','scout','internal',2,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('scout_cargo_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','scout','internal',3,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('scout_fixed_forward','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','scout','hardpoint',0,X'00000000',X'000000bf',X'000068c1',X'00000000',X'00000000',X'000080bf','fixed_forward',X'00000000',X'00800944',X'0ad7a33d',X'0ad7a33d',X'00000000',X'00000000','fixed_pulse');
INSERT INTO slots VALUES('scout_external_turret','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','scout','hardpoint',1,X'00000000',X'6666c63f',X'0000c040',X'00000000',X'00000000',X'000080bf','external',X'00000040',X'0080d443',X'db0f4940',X'6666663f',X'00000040',X'8fc2f53c','turret_pulse');
INSERT INTO slots VALUES('hauler_engine_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','internal',0,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('hauler_generator_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','internal',1,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('hauler_capacitor_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','internal',2,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('hauler_cargo_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','internal',3,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('hauler_repair_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','internal',4,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('hauler_production_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','internal',5,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('hauler_external_defense','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','hardpoint',0,X'00000000',X'7b145241',X'3333bb41',X'00000000',X'00000000',X'000080bf','external',X'0000a040',X'0000af43',X'db0f4940',X'6666663f',X'0000803f',X'cdcc4c3d','turret_pulse');
INSERT INTO slots VALUES('hauler_defense_port','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','hardpoint',1,X'000078c1',X'66662640',X'000050c2',X'00000000',X'00000000',X'000080bf','external',X'0000a040',X'0000af43',X'db0f4940',X'6666663f',X'0000803f',X'cdcc4c3d','turret_pulse');
INSERT INTO slots VALUES('hauler_defense_stbd','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','hauler','hardpoint',2,X'00007841',X'66662640',X'000050c2',X'00000000',X'00000000',X'000080bf','external',X'0000a040',X'0000af43',X'db0f4940',X'6666663f',X'0000803f',X'cdcc4c3d','turret_pulse');
INSERT INTO slots VALUES('miner_engine_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','internal',0,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('miner_generator_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','internal',1,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('miner_capacitor_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','internal',2,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('miner_cargo_bay','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','internal',3,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL,NULL);
INSERT INTO slots VALUES('miner_turret_0','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','hardpoint',0,X'00000000',X'00000441',X'3333a741',X'00000000',X'00000000',X'000080bf','rotating_turret',X'00000040',X'0000c843',X'db0f4940',X'cdcc8c3f',X'0000c03f',X'295c0f3d','turret_pulse');
INSERT INTO slots VALUES('miner_utility_0','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','hardpoint',1,X'1f8533c1',X'986e9240',X'ec513cc2',X'00000000',X'00000000',X'000080bf','utility',X'00000000',X'00002043',X'cdcc4c3f',X'cdcc4c3f',X'00000000',X'00000000',NULL);
INSERT INTO slots VALUES('miner_utility_1','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','hardpoint',2,X'1f853341',X'986e9240',X'ec513cc2',X'00000000',X'00000000',X'000080bf','utility',X'00000000',X'00002043',X'cdcc4c3f',X'cdcc4c3f',X'00000000',X'00000000',NULL);
INSERT INTO slots VALUES('miner_utility_2','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','hardpoint',3,X'00000000',X'b072b840',X'1f8507c2',X'00000000',X'00000000',X'000080bf','utility',X'00000000',X'00002043',X'cdcc4c3f',X'cdcc4c3f',X'00000000',X'00000000',NULL);
INSERT INTO slots VALUES('miner_turret_1','navpoint-m2',1,'navpoint-m2-sqlite','ship_class','miner','hardpoint',4,X'00000000',X'd7a3c840',X'cdccb8c1',X'00000000',X'00000000',X'000080bf','rotating_turret',X'00000040',X'0000c843',X'db0f4940',X'cdcc8c3f',X'0000c03f',X'295c0f3d','turret_pulse');
INSERT INTO slots VALUES('station_defense_turret','navpoint-m2',1,'navpoint-m2-sqlite','station','generic','hardpoint',0,X'00000000',X'00005041',X'0000c0c0',X'00000000',X'00000000',X'000080bf','rotating_turret',X'00000040',X'0000fa43',X'66660640',X'0000803f',X'0000c03f',X'295c0f3d','turret_pulse');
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
INSERT INTO slot_compatibility VALUES('standard_engine_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','standard_engine_bay',X'00000006656e67696e65',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('standard_generator_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','standard_generator_bay',X'0000000967656e657261746f72',X'00000005736d616c6c000000066d656469756d',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('standard_capacitor_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','standard_capacitor_bay',X'00000009636170616369746f72',X'00000005736d616c6c000000066d656469756d',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('standard_cargo_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','standard_cargo_bay',X'00000005636172676f',X'00000005736d616c6c000000066d656469756d',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('standard_utility_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','standard_utility_bay',X'000000077574696c697479',X'00000005736d616c6c000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('standard_fixed_forward_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','standard_fixed_forward',X'00000006776561706f6e',X'00000005736d616c6c000000066d656469756d',X'',X'0000000d66697865645f666f7277617264','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('standard_external_fixed_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','standard_external_fixed',X'00000006776561706f6e',X'00000005736d616c6c000000066d656469756d',X'',X'0000000865787465726e616c','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('standard_rotating_turret_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','standard_rotating_turret',X'00000006776561706f6e00000007646566656e7365',X'00000005736d616c6c000000066d656469756d',X'',X'0000000f726f746174696e675f747572726574','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('scout_engine_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','scout_engine_bay',X'00000006656e67696e65',X'00000005736d616c6c000000066d656469756d',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('scout_generator_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','scout_generator_bay',X'0000000967656e657261746f72',X'00000005736d616c6c000000066d656469756d',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('scout_capacitor_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','scout_capacitor_bay',X'00000009636170616369746f72',X'00000005736d616c6c000000066d656469756d',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('scout_cargo_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','scout_cargo_bay',X'00000005636172676f',X'00000005736d616c6c000000066d656469756d',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('scout_fixed_forward_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','scout_fixed_forward',X'00000006776561706f6e',X'00000005736d616c6c000000066d656469756d',X'',X'0000000d66697865645f666f7277617264','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('scout_external_turret_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','scout_external_turret',X'00000006776561706f6e00000007646566656e7365',X'00000005736d616c6c000000066d656469756d',X'',X'0000000865787465726e616c','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('hauler_engine_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_engine_bay',X'00000006656e67696e65',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('hauler_generator_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_generator_bay',X'0000000967656e657261746f72',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('hauler_capacitor_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_capacitor_bay',X'00000009636170616369746f72',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('hauler_cargo_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_cargo_bay',X'00000005636172676f',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('hauler_repair_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_repair_bay',X'00000006726570616972',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('hauler_production_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_production_bay',X'0000000a70726f64756374696f6e',X'000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('hauler_external_defense_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_external_defense',X'00000006776561706f6e00000007646566656e7365',X'000000066d656469756d000000056c61726765',X'',X'0000000865787465726e616c','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('hauler_defense_port_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_defense_port',X'00000006776561706f6e00000007646566656e7365',X'000000066d656469756d000000056c61726765',X'',X'0000000865787465726e616c','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('hauler_defense_stbd_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','hauler_defense_stbd',X'00000006776561706f6e00000007646566656e7365',X'000000066d656469756d000000056c61726765',X'',X'0000000865787465726e616c','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('miner_engine_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_engine_bay',X'00000006656e67696e65',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('miner_generator_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_generator_bay',X'0000000967656e657261746f72',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('miner_capacitor_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_capacitor_bay',X'00000009636170616369746f72',X'00000005736d616c6c000000066d656469756d',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('miner_cargo_bay_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_cargo_bay',X'00000005636172676f',X'000000066d656469756d000000056c61726765',X'',X'','internal_v1');
INSERT INTO slot_compatibility VALUES('miner_turret_0_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_turret_0',X'00000006776561706f6e00000007646566656e7365',X'00000005736d616c6c000000066d656469756d',X'',X'0000000f726f746174696e675f747572726574','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('miner_utility_0_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_utility_0',X'000000077574696c697479',X'00000005736d616c6c000000066d656469756d',X'',X'000000077574696c697479','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('miner_utility_1_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_utility_1',X'000000077574696c697479',X'00000005736d616c6c000000066d656469756d',X'',X'000000077574696c697479','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('miner_utility_2_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_utility_2',X'000000077574696c697479',X'00000005736d616c6c000000066d656469756d',X'',X'000000077574696c697479','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('miner_turret_1_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','miner_turret_1',X'00000006776561706f6e00000007646566656e7365',X'00000005736d616c6c000000066d656469756d',X'',X'0000000f726f746174696e675f747572726574','hardpoint_rest_v1');
INSERT INTO slot_compatibility VALUES('station_defense_turret_compatibility','navpoint-m2',1,'navpoint-m2-sqlite','station_defense_turret',X'00000007646566656e7365',X'000000066d656469756d000000056c61726765',X'0000000c7475727265745f70756c7365',X'0000000f726f746174696e675f747572726574','hardpoint_rest_v1');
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
INSERT INTO default_loadouts VALUES('standard_default','navpoint-m2',1,'navpoint-m2-sqlite','standard',NULL,NULL,0);
INSERT INTO default_loadouts VALUES('scout_default','navpoint-m2',1,'navpoint-m2-sqlite','scout',NULL,NULL,0);
INSERT INTO default_loadouts VALUES('hauler_default','navpoint-m2',1,'navpoint-m2-sqlite','hauler',NULL,NULL,0);
INSERT INTO default_loadouts VALUES('miner_default','navpoint-m2',1,'navpoint-m2-sqlite','miner',NULL,NULL,0);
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
INSERT INTO default_loadout_entries VALUES('standard_default_0','navpoint-m2',1,'navpoint-m2-sqlite','standard_default','standard_engine','standard_engine_bay','internal',0,1,0);
INSERT INTO default_loadout_entries VALUES('standard_default_1','navpoint-m2',1,'navpoint-m2-sqlite','standard_default','standard_generator','standard_generator_bay','internal',1,1,1);
INSERT INTO default_loadout_entries VALUES('standard_default_2','navpoint-m2',1,'navpoint-m2-sqlite','standard_default','standard_capacitor','standard_capacitor_bay','internal',2,1,2);
INSERT INTO default_loadout_entries VALUES('standard_default_3','navpoint-m2',1,'navpoint-m2-sqlite','standard_default','standard_cargo','standard_cargo_bay','internal',3,1,3);
INSERT INTO default_loadout_entries VALUES('standard_default_4','navpoint-m2',1,'navpoint-m2-sqlite','standard_default','fixed_pulse_module','standard_fixed_forward','hardpoint',0,0,4);
INSERT INTO default_loadout_entries VALUES('standard_default_5','navpoint-m2',1,'navpoint-m2-sqlite','standard_default','turret_pulse_module','standard_rotating_turret','hardpoint',2,0,5);
INSERT INTO default_loadout_entries VALUES('scout_default_0','navpoint-m2',1,'navpoint-m2-sqlite','scout_default','scout_engine','scout_engine_bay','internal',0,1,0);
INSERT INTO default_loadout_entries VALUES('scout_default_1','navpoint-m2',1,'navpoint-m2-sqlite','scout_default','scout_generator','scout_generator_bay','internal',1,1,1);
INSERT INTO default_loadout_entries VALUES('scout_default_2','navpoint-m2',1,'navpoint-m2-sqlite','scout_default','scout_capacitor','scout_capacitor_bay','internal',2,1,2);
INSERT INTO default_loadout_entries VALUES('scout_default_3','navpoint-m2',1,'navpoint-m2-sqlite','scout_default','scout_cargo','scout_cargo_bay','internal',3,1,3);
INSERT INTO default_loadout_entries VALUES('scout_default_4','navpoint-m2',1,'navpoint-m2-sqlite','scout_default','scout_fixed_pulse_module','scout_fixed_forward','hardpoint',0,0,4);
INSERT INTO default_loadout_entries VALUES('scout_default_5','navpoint-m2',1,'navpoint-m2-sqlite','scout_default','turret_pulse_module','scout_external_turret','hardpoint',1,0,5);
INSERT INTO default_loadout_entries VALUES('hauler_default_0','navpoint-m2',1,'navpoint-m2-sqlite','hauler_default','hauler_engine','hauler_engine_bay','internal',0,1,0);
INSERT INTO default_loadout_entries VALUES('hauler_default_1','navpoint-m2',1,'navpoint-m2-sqlite','hauler_default','hauler_generator','hauler_generator_bay','internal',1,1,1);
INSERT INTO default_loadout_entries VALUES('hauler_default_2','navpoint-m2',1,'navpoint-m2-sqlite','hauler_default','hauler_capacitor','hauler_capacitor_bay','internal',2,1,2);
INSERT INTO default_loadout_entries VALUES('hauler_default_3','navpoint-m2',1,'navpoint-m2-sqlite','hauler_default','hauler_cargo','hauler_cargo_bay','internal',3,1,3);
INSERT INTO default_loadout_entries VALUES('miner_default_0','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','miner_engine','miner_engine_bay','internal',0,1,0);
INSERT INTO default_loadout_entries VALUES('miner_default_1','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','miner_generator','miner_generator_bay','internal',1,1,1);
INSERT INTO default_loadout_entries VALUES('miner_default_2','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','miner_capacitor','miner_capacitor_bay','internal',2,1,2);
INSERT INTO default_loadout_entries VALUES('miner_default_3','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','miner_cargo','miner_cargo_bay','internal',3,1,3);
INSERT INTO default_loadout_entries VALUES('miner_default_4','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','turret_pulse_module','miner_turret_0','hardpoint',0,0,4);
INSERT INTO default_loadout_entries VALUES('miner_default_5','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','mining_laser','miner_utility_0','hardpoint',1,1,5);
INSERT INTO default_loadout_entries VALUES('miner_default_6','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','mining_laser','miner_utility_1','hardpoint',2,1,6);
INSERT INTO default_loadout_entries VALUES('miner_default_7','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','mining_laser','miner_utility_2','hardpoint',3,1,7);
INSERT INTO default_loadout_entries VALUES('miner_default_8','navpoint-m2',1,'navpoint-m2-sqlite','miner_default','turret_pulse_module','miner_turret_1','hardpoint',4,0,8);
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
INSERT INTO recipes VALUES('alloy_from_ore','navpoint-m2',1,'navpoint-m2-sqlite',1,X'00000040',X'00008041',NULL,NULL);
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
INSERT INTO recipe_stacks VALUES('alloy_from_ore_input_0','navpoint-m2',1,'navpoint-m2-sqlite','alloy_from_ore','ore','input',X'00000040',0);
INSERT INTO recipe_stacks VALUES('alloy_from_ore_output_0','navpoint-m2',1,'navpoint-m2-sqlite','alloy_from_ore','alloy','output',X'0000803f',0);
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
INSERT INTO content_package_manifest VALUES('navpoint-m2-sqlite',1,'navpoint-m2','8c22f1d10a876734f4b2074471193e0576406f4d88f195f12f46569b9e76722c','sqlite/1','implemented_m2','active','navpoint_simulation::definitions@0.1.0');
CREATE TABLE ship_stats (
    asset_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    size TEXT NOT NULL CHECK (size IN ('S', 'M', 'L', 'XL', 'XXL')),
    ship_class_id TEXT,
    hull_max REAL NOT NULL CHECK (hull_max > 0),
    cargo_hull_volume REAL NOT NULL CHECK (cargo_hull_volume >= 0),
    shield_max REAL NOT NULL CHECK (shield_max >= 0)
);
INSERT INTO ship_stats VALUES('ship.m2.scout','Lotse','S','scout',320.0,110.0,160.0);
INSERT INTO ship_stats VALUES('ship.m2.standard','Kompass','S','standard',500.0,240.0,260.0);
INSERT INTO ship_stats VALUES('ship.concept.14.allrounder','Meridian','M',NULL,700.0,150.0,700.0);
INSERT INTO ship_stats VALUES('ship.concept.19.kuestenspeer','Passat','M',NULL,600.0,60.0,480.0);
INSERT INTO ship_stats VALUES('ship.concept.15.dauerwache','Horizont','L',NULL,1400.0,200.0,2200.0);
INSERT INTO ship_stats VALUES('ship.concept.09.kurier','Depesche','S',NULL,280.0,60.0,180.0);
INSERT INTO ship_stats VALUES('ship.concept.08.kontor','Kogge','M',NULL,680.0,250.0,650.0);
INSERT INTO ship_stats VALUES('ship.m2.hauler','Holk','L','hauler',900.0,200.0,1400.0);
INSERT INTO ship_stats VALUES('ship.concept.07.karawane','Galeone','L',NULL,1100.0,400.0,1700.0);
INSERT INTO ship_stats VALUES('ship.concept.31.kleinschuerfer','Maulwurf','S',NULL,420.0,30.0,200.0);
INSERT INTO ship_stats VALUES('ship.concept.11.schuerfer','Dachs','M','miner',620.0,0.0,650.0);
INSERT INTO ship_stats VALUES('ship.concept.05.pfeil','Sperber','S',NULL,260.0,10.0,140.0);
INSERT INTO ship_stats VALUES('ship.concept.21.glaskanne','Hornisse','M',NULL,350.0,20.0,240.0);
INSERT INTO ship_stats VALUES('ship.concept.28.sturmgeleit','Seeadler','XL',NULL,2200.0,250.0,4000.0);
INSERT INTO ship_stats VALUES('ship.concept.25.kronentraeger','Horst','XXL',NULL,3200.0,500.0,6000.0);
INSERT INTO ship_stats VALUES('ship.concept.01.werft','Amboss','M',NULL,850.0,160.0,800.0);
INSERT INTO ship_stats VALUES('ship.concept.24.tanker','Zisterne','L',NULL,1000.0,900.0,1600.0);
INSERT INTO ship_stats VALUES('ship.concept.32.zubringer','Schwalbe','S',NULL,340.0,20.0,180.0);
INSERT INTO ship_stats VALUES('ship.concept.33.faehre','Kranich','M',NULL,650.0,80.0,600.0);
INSERT INTO ship_stats VALUES('ship.concept.34.liner','Albatros','L',NULL,1100.0,150.0,1500.0);
INSERT INTO ship_stats VALUES('ship.concept.35.rettung','Storch','S',NULL,450.0,40.0,240.0);
INSERT INTO ship_stats VALUES('ship.concept.36.schlepper','Biber','M',NULL,750.0,40.0,550.0);
INSERT INTO ship_stats VALUES('ship.concept.37.patrouille','Habicht','S',NULL,480.0,20.0,280.0);
INSERT INTO ship_stats VALUES('ship.concept.12.gassammler','Pelikan','M',NULL,620.0,0.0,600.0);
INSERT INTO ship_stats VALUES('ship.concept.38.kleingassammler','Libelle','S',NULL,400.0,30.0,180.0);
CREATE TABLE ship_equipment (
    asset_id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    utility_slots INTEGER NOT NULL CHECK (utility_slots > 0),
    default_utility TEXT NOT NULL,
    scanner_range REAL NOT NULL CHECK (scanner_range > 0),
    decoy_launchers INTEGER NOT NULL CHECK (decoy_launchers > 0),
    decoy_capacity INTEGER NOT NULL CHECK (decoy_capacity > 0)
);
INSERT INTO ship_equipment VALUES('ship.m2.scout','Lotse',1,'-',1200.0,2,24);
INSERT INTO ship_equipment VALUES('ship.m2.standard','Kompass',1,'-',1200.0,2,24);
INSERT INTO ship_equipment VALUES('ship.concept.14.allrounder','Meridian',3,'utility.mining,utility.mining,utility.repair',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.concept.19.kuestenspeer','Passat',1,'utility.jammer',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.concept.15.dauerwache','Horizont',3,'utility.jammer,utility.jammer,utility.emp',2200.0,4,80);
INSERT INTO ship_equipment VALUES('ship.concept.09.kurier','Depesche',1,'utility.cloak',1200.0,2,24);
INSERT INTO ship_equipment VALUES('ship.concept.08.kontor','Kogge',2,'utility.transfer,utility.shield_booster',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.m2.hauler','Holk',2,'utility.transfer,-',2200.0,4,80);
INSERT INTO ship_equipment VALUES('ship.concept.07.karawane','Galeone',6,'utility.transfer,utility.transfer,utility.transfer,utility.transfer,utility.jammer,utility.jammer',2200.0,4,80);
INSERT INTO ship_equipment VALUES('ship.concept.31.kleinschuerfer','Maulwurf',1,'utility.mining',1200.0,2,24);
INSERT INTO ship_equipment VALUES('ship.concept.11.schuerfer','Dachs',3,'utility.mining,utility.mining,utility.mining',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.concept.05.pfeil','Sperber',1,'utility.jammer',1200.0,2,24);
INSERT INTO ship_equipment VALUES('ship.concept.21.glaskanne','Hornisse',1,'utility.cloak',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.concept.28.sturmgeleit','Seeadler',2,'utility.jammer,utility.emp',2800.0,4,96);
INSERT INTO ship_equipment VALUES('ship.concept.25.kronentraeger','Horst',8,'utility.hangar,utility.hangar,utility.hangar,utility.hangar,utility.shield_booster,utility.shield_booster,utility.jammer,utility.jammer',3500.0,4,128);
INSERT INTO ship_equipment VALUES('ship.concept.01.werft','Amboss',4,'utility.repair,utility.repair,utility.transfer,utility.transfer',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.concept.24.tanker','Zisterne',4,'utility.transfer,utility.transfer,utility.transfer,utility.repair',2200.0,4,80);
INSERT INTO ship_equipment VALUES('ship.concept.32.zubringer','Schwalbe',1,'utility.shield_booster',1200.0,2,24);
INSERT INTO ship_equipment VALUES('ship.concept.33.faehre','Kranich',1,'utility.shield_booster',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.concept.34.liner','Albatros',2,'utility.shield_booster,utility.jammer',2200.0,4,80);
INSERT INTO ship_equipment VALUES('ship.concept.35.rettung','Storch',1,'utility.repair',1200.0,2,24);
INSERT INTO ship_equipment VALUES('ship.concept.36.schlepper','Biber',2,'utility.repair,utility.transfer',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.concept.37.patrouille','Habicht',1,'utility.jammer',1200.0,2,24);
INSERT INTO ship_equipment VALUES('ship.concept.12.gassammler','Pelikan',1,'-',1600.0,2,32);
INSERT INTO ship_equipment VALUES('ship.concept.38.kleingassammler','Libelle',1,'-',1200.0,2,24);
CREATE TABLE utility_equipment (
    equipment_id TEXT NOT NULL,
    size TEXT NOT NULL CHECK (size IN ('S', 'M', 'L')),
    name TEXT NOT NULL,
    energy_per_second REAL NOT NULL CHECK (energy_per_second >= 0),
    range REAL NOT NULL CHECK (range >= 0),
    duration_seconds REAL NOT NULL CHECK (duration_seconds >= 0),
    cooldown_seconds REAL NOT NULL CHECK (cooldown_seconds >= 0),
    magnitude REAL NOT NULL CHECK (magnitude >= 0),
    magnitude_meaning TEXT NOT NULL,
    effective INTEGER NOT NULL CHECK (effective IN (0, 1)),
    PRIMARY KEY (equipment_id, size)
);
INSERT INTO utility_equipment VALUES('utility.cloak','S','Tarnung',20.0,0.0,20.0,40.0,0.0,'keine',0);
INSERT INTO utility_equipment VALUES('utility.cloak','M','Tarnung',32.0,0.0,15.0,45.0,0.0,'keine',0);
INSERT INTO utility_equipment VALUES('utility.jammer','S','Stoersender',6.0,500.0,0.0,0.0,1.39999997615814209,'Faktor Erfassungsdauer',0);
INSERT INTO utility_equipment VALUES('utility.jammer','M','Stoersender',10.0,650.0,0.0,0.0,1.5,'Faktor Erfassungsdauer',0);
INSERT INTO utility_equipment VALUES('utility.jammer','L','Stoersender',16.0,800.0,0.0,0.0,1.60000002384185791,'Faktor Erfassungsdauer',0);
INSERT INTO utility_equipment VALUES('utility.emp','S','EMP',0.0,200.0,2.0,30.0,2.0,'Ausfall in s',0);
INSERT INTO utility_equipment VALUES('utility.emp','M','EMP',0.0,300.0,3.0,35.0,3.0,'Ausfall in s',0);
INSERT INTO utility_equipment VALUES('utility.emp','L','EMP',0.0,400.0,4.0,40.0,4.0,'Ausfall in s',0);
INSERT INTO utility_equipment VALUES('utility.shield_booster','S','Schildverstaerker',0.0,0.0,0.0,0.0,0.25,'Anteil Schildkapazitaet',1);
INSERT INTO utility_equipment VALUES('utility.shield_booster','M','Schildverstaerker',0.0,0.0,0.0,0.0,0.25,'Anteil Schildkapazitaet',1);
INSERT INTO utility_equipment VALUES('utility.shield_booster','L','Schildverstaerker',0.0,0.0,0.0,0.0,0.25,'Anteil Schildkapazitaet',1);
INSERT INTO utility_equipment VALUES('utility.mining','S','Bergbau',8.0,160.0,0.0,0.0,2.0,'Einheiten je s',0);
INSERT INTO utility_equipment VALUES('utility.mining','M','Bergbau',16.0,160.0,0.0,0.0,4.0,'Einheiten je s',0);
INSERT INTO utility_equipment VALUES('utility.mining','L','Bergbau',32.0,160.0,0.0,0.0,8.0,'Einheiten je s',0);
INSERT INTO utility_equipment VALUES('utility.repair','S','Reparatur',12.0,120.0,0.0,0.0,30.0,'Huelle je s',0);
INSERT INTO utility_equipment VALUES('utility.repair','M','Reparatur',24.0,150.0,0.0,0.0,60.0,'Huelle je s',0);
INSERT INTO utility_equipment VALUES('utility.repair','L','Reparatur',48.0,180.0,0.0,0.0,120.0,'Huelle je s',0);
INSERT INTO utility_equipment VALUES('utility.transfer','S','Transfer',8.0,150.0,0.0,0.0,20.0,'Volumen je s',0);
INSERT INTO utility_equipment VALUES('utility.transfer','M','Transfer',16.0,350.0,0.0,0.0,50.0,'Volumen je s',0);
INSERT INTO utility_equipment VALUES('utility.transfer','L','Transfer',32.0,600.0,0.0,0.0,120.0,'Volumen je s',0);
INSERT INTO utility_equipment VALUES('utility.hangar','L','Hangar',64.0,0.0,0.0,0.0,4.0,'Hangarplaetze',0);
CREATE TABLE decoy_ammunition (
    ammunition_id TEXT PRIMARY KEY,
    alloy_per_unit REAL NOT NULL CHECK (alloy_per_unit > 0),
    ore_per_unit REAL NOT NULL CHECK (ore_per_unit > 0),
    units_per_second REAL NOT NULL CHECK (units_per_second > 0),
    units_per_launcher INTEGER NOT NULL CHECK (units_per_launcher > 0),
    salvo_cooldown_seconds REAL NOT NULL CHECK (salvo_cooldown_seconds >= 0)
);
INSERT INTO decoy_ammunition VALUES('ammunition.decoy',0.1000000014901161194,0.1000000014901161194,2.5,4,3.0);
CREATE UNIQUE INDEX content_package_one_active
    ON content_package_manifest(activation_status)
    WHERE activation_status = 'active';
COMMIT;
PRAGMA user_version=1;
