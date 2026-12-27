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
    fixed_delta_seconds BYTEA NOT NULL,
    game_version TEXT NOT NULL,
    checksum TEXT NOT NULL,
    inactive_sectors_blob BYTEA NOT NULL DEFAULT ''::bytea
);
CREATE TABLE sectors (
    sector_id TEXT PRIMARY KEY,
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    world_id TEXT NOT NULL,
    shard_id TEXT NOT NULL,
    numeric_sector_id INTEGER NOT NULL DEFAULT 0,
    game_stock_mode INTEGER NOT NULL DEFAULT 0,
    is_planet_sector INTEGER NOT NULL DEFAULT 0,
    half_extents_x BYTEA NOT NULL,
    half_extents_y BYTEA NOT NULL,
    half_extents_z BYTEA NOT NULL,
    activation_radius BYTEA NOT NULL,
    player_acceleration BYTEA NOT NULL,
    player_max_speed BYTEA NOT NULL,
    player_brake_deceleration BYTEA NOT NULL,
    player_brake_input_deceleration BYTEA NOT NULL,
    player_turn_speed BYTEA NOT NULL,
    player_pitch_speed BYTEA NOT NULL,
    player_max_pitch BYTEA NOT NULL,
    npc_speed BYTEA NOT NULL,
    inactive_motion_scale BYTEA NOT NULL,
    undock_offset BYTEA NOT NULL
);
CREATE TABLE entities (
    entity_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    sector_ordinal INTEGER NOT NULL,
    entity_kind TEXT NOT NULL,
    position_x BYTEA NOT NULL,
    position_y BYTEA NOT NULL,
    position_z BYTEA NOT NULL,
    velocity_x BYTEA NOT NULL,
    velocity_y BYTEA NOT NULL,
    velocity_z BYTEA NOT NULL,
    heading_yaw BYTEA NOT NULL,
    heading_pitch BYTEA NOT NULL,
    activity TEXT NOT NULL,
    legacy_role TEXT NOT NULL,
    legacy_ordinal INTEGER,
    registry_ship_ordinal INTEGER,
    registry_station_ordinal INTEGER,
    registry_npc_ordinal INTEGER,
    has_player_marker INTEGER NOT NULL,
    UNIQUE(sector_id, sector_ordinal)
);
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
CREATE UNIQUE INDEX ships_one_sector_player
    ON ships(sector_id)
    WHERE is_sector_player = 1;
CREATE TABLE ship_state (
    ship_id TEXT PRIMARY KEY REFERENCES ships(ship_id),
    hull BYTEA NOT NULL,
    hull_max BYTEA NOT NULL,
    mass_dry BYTEA NOT NULL,
    reference_mass BYTEA NOT NULL,
    module_mass BYTEA NOT NULL,
    cargo_mass BYTEA NOT NULL,
    total_mass BYTEA NOT NULL,
    mass_factor BYTEA NOT NULL,
    propulsion_supply_ratio BYTEA NOT NULL,
    last_propulsion_demand BYTEA NOT NULL
);
CREATE TABLE control_state (
    ship_id TEXT PRIMARY KEY REFERENCES ships(ship_id),
    docked_to_entity_id TEXT REFERENCES entities(entity_id),
    legacy_throttle BYTEA,
    legacy_turn BYTEA,
    legacy_pitch BYTEA,
    legacy_dock_requested INTEGER,
    component_throttle BYTEA,
    component_turn BYTEA,
    component_pitch BYTEA,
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
CREATE TABLE npc_motion_state (
    ship_id TEXT PRIMARY KEY REFERENCES ships(ship_id),
    waypoint_0_x BYTEA NOT NULL,
    waypoint_0_y BYTEA NOT NULL,
    waypoint_0_z BYTEA NOT NULL,
    waypoint_1_x BYTEA NOT NULL,
    waypoint_1_y BYTEA NOT NULL,
    waypoint_1_z BYTEA NOT NULL,
    target_index INTEGER NOT NULL,
    arrival_radius BYTEA NOT NULL
);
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
    hull BYTEA NOT NULL,
    active INTEGER NOT NULL,
    UNIQUE(ship_id, installation_state, installation_ordinal)
);
CREATE TABLE stations (
    station_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    docking_radius BYTEA NOT NULL,
    station_type_id TEXT,
    station_complex_id TEXT,
    faction_id TEXT,
    station_module_next_instance_id TEXT NOT NULL,
    buffer_volume BYTEA NOT NULL,
    buffer_mass BYTEA NOT NULL
);
CREATE TABLE station_modules (
    station_id TEXT NOT NULL REFERENCES stations(station_id),
    module_instance_id TEXT NOT NULL UNIQUE,
    definition_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    installation_ordinal INTEGER NOT NULL,
    hull BYTEA NOT NULL,
    active INTEGER NOT NULL,
    repair_enabled INTEGER NOT NULL,
    repair_target_entity_id TEXT REFERENCES entities(entity_id),
    repair_target_module_id TEXT,
    PRIMARY KEY(station_id, module_instance_id),
    UNIQUE(station_id, installation_ordinal)
);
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
    aim_x BYTEA NOT NULL,
    aim_y BYTEA NOT NULL,
    aim_z BYTEA NOT NULL,
    charge BYTEA NOT NULL,
    cooldown_remaining BYTEA NOT NULL,
    ammo INTEGER NOT NULL,
    energy_demand BYTEA
);
CREATE UNIQUE INDEX weapon_runtime_one_current_mount
    ON weapon_runtime(owner_entity_id, state_scope, slot_id, slot_ordinal)
    WHERE state_scope = 'current';
CREATE TABLE production_runtime (
    station_module_id TEXT PRIMARY KEY,
    station_id TEXT NOT NULL,
    recipe_id TEXT,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    running INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    progress_seconds BYTEA NOT NULL,
    energy_invested BYTEA NOT NULL,
    completed INTEGER NOT NULL,
    pending_reported INTEGER NOT NULL,
    FOREIGN KEY(station_id, station_module_id)
        REFERENCES station_modules(station_id, module_instance_id),
    UNIQUE(station_id, station_module_id)
);
CREATE TABLE production_reservations (
    station_module_id TEXT NOT NULL,
    station_id TEXT NOT NULL,
    stack_ordinal INTEGER NOT NULL,
    resource_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    quantity BYTEA NOT NULL,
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
    quantity BYTEA NOT NULL,
    PRIMARY KEY(station_module_id, output_ordinal),
    FOREIGN KEY(station_id, station_module_id)
        REFERENCES production_runtime(station_id, station_module_id)
);
CREATE TABLE cargo_holds (
    cargo_hold_id TEXT PRIMARY KEY,
    owner_entity_id TEXT NOT NULL REFERENCES entities(entity_id),
    hold_kind TEXT NOT NULL,
    volume_capacity BYTEA NOT NULL,
    mass_capacity BYTEA NOT NULL,
    UNIQUE(owner_entity_id, hold_kind)
);
CREATE TABLE cargo_stacks (
    cargo_hold_id TEXT NOT NULL REFERENCES cargo_holds(cargo_hold_id),
    stack_ordinal INTEGER NOT NULL,
    resource_id TEXT NOT NULL,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    quantity BYTEA NOT NULL,
    PRIMARY KEY(cargo_hold_id, stack_ordinal)
);
CREATE TABLE energy_states (
    owner_entity_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    stored BYTEA NOT NULL,
    capacity BYTEA NOT NULL,
    generation_rate BYTEA NOT NULL,
    last_generation BYTEA NOT NULL,
    last_requested BYTEA NOT NULL,
    last_allocated BYTEA NOT NULL,
    last_stored_before BYTEA NOT NULL,
    last_curtailed BYTEA NOT NULL,
    propulsion_supply_ratio BYTEA NOT NULL,
    station_module_limits_enforced INTEGER NOT NULL
);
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
    requested_rate BYTEA NOT NULL,
    requested_energy BYTEA NOT NULL,
    allocated_energy BYTEA NOT NULL,
    allocated_rate BYTEA NOT NULL,
    supply_ratio BYTEA NOT NULL,
    PRIMARY KEY(owner_entity_id, tick, consumer_key),
    UNIQUE(owner_entity_id, tick, consumer_ordinal),
    FOREIGN KEY(owner_entity_id) REFERENCES energy_states(owner_entity_id)
);
CREATE TABLE station_hull (
    station_id TEXT PRIMARY KEY REFERENCES stations(station_id),
    hull BYTEA NOT NULL,
    hull_max BYTEA NOT NULL
);
CREATE TABLE station_inventories (
    station_inventory_id TEXT PRIMARY KEY,
    station_id TEXT NOT NULL UNIQUE REFERENCES stations(station_id),
    cargo_hold_id TEXT NOT NULL UNIQUE REFERENCES cargo_holds(cargo_hold_id),
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    allow_load INTEGER NOT NULL,
    allow_unload INTEGER NOT NULL,
    allowed_classes BYTEA NOT NULL,
    offered_classes BYTEA NOT NULL
);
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
    payload BYTEA NOT NULL,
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
    quantity BYTEA,
    direction TEXT,
    flag_value INTEGER,
    content_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    result TEXT,
    receipt BYTEA,
    drain_offset INTEGER,
    PRIMARY KEY(world_id, shard_id, queue_sequence)
);
CREATE UNIQUE INDEX command_queue_idempotency
    ON command_queue(world_id, shard_id, issuer_id, idempotency_key)
    WHERE idempotency_key IS NOT NULL;
CREATE TABLE legacy_id_mappings (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    owner_id TEXT NOT NULL,
    legacy_kind TEXT NOT NULL,
    legacy_id TEXT NOT NULL,
    new_stable_id TEXT NOT NULL,
    migration_id TEXT,
    PRIMARY KEY(save_id, owner_id, legacy_kind, legacy_id)
);
CREATE TABLE rng_streams (
    world_id TEXT NOT NULL,
    shard_id TEXT NOT NULL,
    rng_stream_id TEXT NOT NULL,
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    algorithm_version TEXT NOT NULL,
    state_words BYTEA NOT NULL,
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

-- Save migration history is distinct from the internal database migrator.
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

-- Documented future/unimplemented runtime tables; no repository writes these.
CREATE TABLE deposit_instances (
    deposit_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    deposit_type_id TEXT NOT NULL,
    remaining_quantity BYTEA,
    depleted INTEGER,
    respawn_event_id TEXT
);
CREATE TABLE mining_runtime (
    mining_runtime_id TEXT PRIMARY KEY,
    ship_id TEXT REFERENCES ships(ship_id),
    module_instance_id TEXT,
    weapon_runtime_id TEXT,
    deposit_id TEXT,
    allocated_energy BYTEA,
    progress BYTEA,
    yield_remainder BYTEA,
    cargo_hold_id TEXT,
    command_id TEXT
);
CREATE TABLE station_trade_offers (
    station_id TEXT NOT NULL REFERENCES stations(station_id),
    resource_id TEXT NOT NULL,
    offer_version INTEGER NOT NULL,
    unreserved_quantity BYTEA NOT NULL,
    offered_classes BYTEA,
    ask_price BYTEA,
    bid_price BYTEA,
    reservation_id TEXT,
    valid_until_tick INTEGER,
    PRIMARY KEY(station_id, resource_id, offer_version)
);
CREATE TABLE credit_accounts (
    account_id TEXT PRIMARY KEY,
    owner_kind TEXT NOT NULL,
    owner_id TEXT NOT NULL,
    currency TEXT NOT NULL,
    balance BYTEA NOT NULL,
    version INTEGER NOT NULL
);
CREATE TABLE trade_transactions (
    transaction_id TEXT PRIMARY KEY,
    station_id TEXT NOT NULL,
    resource_id TEXT NOT NULL,
    offer_version INTEGER NOT NULL,
    quantity BYTEA NOT NULL,
    price BYTEA,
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
    resource_delta BYTEA,
    credit_delta BYTEA,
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
    position_x BYTEA NOT NULL,
    position_y BYTEA NOT NULL,
    position_z BYTEA NOT NULL,
    waypoint_ordinal INTEGER NOT NULL,
    arrival_radius BYTEA NOT NULL,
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
CREATE UNIQUE INDEX fleet_one_active_membership
    ON fleet_memberships(ship_id)
    WHERE leave_tick IS NULL;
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
    reward BYTEA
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
    quantity BYTEA NOT NULL,
    cargo_hold_id TEXT REFERENCES cargo_holds(cargo_hold_id),
    state TEXT NOT NULL
);
CREATE TABLE faction_reputation (
    faction_id TEXT NOT NULL,
    subject_id TEXT NOT NULL,
    scope TEXT NOT NULL,
    value BYTEA NOT NULL,
    tick INTEGER NOT NULL,
    reason TEXT,
    PRIMARY KEY(faction_id, subject_id, scope)
);
CREATE TABLE faction_research (
    faction_id TEXT NOT NULL,
    research_id TEXT NOT NULL,
    state TEXT NOT NULL,
    progress BYTEA NOT NULL,
    start_tick INTEGER,
    end_tick INTEGER,
    outpost_id TEXT,
    PRIMARY KEY(faction_id, research_id)
);
CREATE TABLE diplomacy_relations (
    faction_a_id TEXT NOT NULL,
    faction_b_id TEXT NOT NULL,
    state TEXT NOT NULL,
    standing BYTEA,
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
    schedule BYTEA
);
CREATE TABLE trade_route_legs (
    trade_route_id TEXT NOT NULL REFERENCES trade_routes(trade_route_id),
    leg_ordinal INTEGER NOT NULL,
    start_station_id TEXT REFERENCES stations(station_id),
    target_station_id TEXT REFERENCES stations(station_id),
    sector_id TEXT REFERENCES sectors(sector_id),
    gate_link_id TEXT,
    resource_id TEXT,
    quantity_rule BYTEA,
    price_rule BYTEA,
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
    position_x BYTEA,
    position_y BYTEA,
    position_z BYTEA,
    movement_state BYTEA,
    combat_state BYTEA,
    economy_state BYTEA,
    accumulator BYTEA,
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
    location_x BYTEA NOT NULL,
    location_y BYTEA NOT NULL,
    location_z BYTEA NOT NULL,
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
    security_policy BYTEA,
    customs_policy BYTEA,
    gate_permissions BYTEA,
    toll_policy BYTEA,
    blockade_state TEXT,
    effective_tick INTEGER NOT NULL,
    is_current INTEGER NOT NULL,
    role_assignment_id TEXT,
    PRIMARY KEY(sector_id, policy_version)
);
CREATE UNIQUE INDEX sector_hq_one_current
    ON sector_hq_policies(sector_id)
    WHERE is_current = 1;
CREATE TABLE faction_hq_policies (
    faction_id TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    diplomacy_policy BYTEA,
    logistics_policy BYTEA,
    credit_account_id TEXT REFERENCES credit_accounts(account_id),
    is_current INTEGER NOT NULL,
    role_assignment_id TEXT,
    PRIMARY KEY(faction_id, policy_version)
);
CREATE UNIQUE INDEX faction_hq_one_current
    ON faction_hq_policies(faction_id)
    WHERE is_current = 1;
CREATE TABLE police_jurisdictions (
    jurisdiction_id TEXT PRIMARY KEY,
    police_station_id TEXT NOT NULL REFERENCES stations(station_id),
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    local_area BYTEA NOT NULL,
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
    delegated_rules BYTEA
);
CREATE TABLE fleet_base_assignments (
    fleet_base_assignment_id TEXT PRIMARY KEY,
    base_station_id TEXT NOT NULL REFERENCES stations(station_id),
    fleet_id TEXT NOT NULL REFERENCES fleets(fleet_id),
    station_complex_id TEXT REFERENCES station_complexes(station_complex_id),
    command_scope TEXT NOT NULL,
    bundled_roles BYTEA NOT NULL
);
CREATE TABLE gate_endpoints (
    endpoint_id TEXT PRIMARY KEY,
    sector_id TEXT NOT NULL REFERENCES sectors(sector_id),
    entity_id TEXT UNIQUE REFERENCES entities(entity_id),
    position_x BYTEA NOT NULL,
    position_y BYTEA NOT NULL,
    position_z BYTEA NOT NULL,
    gate_class_id TEXT NOT NULL,
    approach_radius BYTEA NOT NULL,
    docking_radius BYTEA NOT NULL
);
CREATE TABLE gate_links (
    link_id TEXT PRIMARY KEY,
    gate_link_type_id TEXT NOT NULL,
    endpoint_a TEXT NOT NULL REFERENCES gate_endpoints(endpoint_id),
    endpoint_b TEXT NOT NULL REFERENCES gate_endpoints(endpoint_id),
    route_flags BYTEA,
    CHECK(endpoint_a <> endpoint_b)
);
CREATE TABLE gate_runtime (
    gate_scope TEXT NOT NULL,
    gate_id TEXT NOT NULL,
    charge BYTEA,
    cooldown BYTEA,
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
    exit_position_x BYTEA,
    exit_position_y BYTEA,
    exit_position_z BYTEA,
    exit_velocity_x BYTEA,
    exit_velocity_y BYTEA,
    exit_velocity_z BYTEA,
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
    delta BYTEA NOT NULL,
    reservation_id TEXT,
    reversal_of TEXT REFERENCES gate_transit_bookings(booking_id)
);
CREATE TABLE customs_rules (
    sector_id TEXT NOT NULL,
    policy_version INTEGER NOT NULL,
    customs_rule_id TEXT NOT NULL,
    cargo_checks BYTEA,
    passenger_checks BYTEA,
    contract_checks BYTEA,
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
    formula BYTEA,
    amount BYTEA,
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
    tick BIGINT NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id)
);
CREATE TABLE inactive_sector_stations (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    station_ordinal INTEGER NOT NULL,
    color_id BIGINT NOT NULL,
    pos_x BYTEA NOT NULL,
    pos_y BYTEA NOT NULL,
    pos_z BYTEA NOT NULL,
    docking_radius BYTEA NOT NULL,
    hull BYTEA NOT NULL,
    hull_max BYTEA NOT NULL,
    energy_stored BYTEA NOT NULL,
    energy_capacity BYTEA NOT NULL,
    energy_rate BYTEA NOT NULL,
    cargo_volume_capacity BYTEA NOT NULL,
    cargo_mass_capacity BYTEA NOT NULL,
    buffer_volume BYTEA NOT NULL,
    buffer_mass BYTEA NOT NULL,
    permissions_allow_load INTEGER NOT NULL,
    permissions_allow_unload INTEGER NOT NULL,
    permissions_allowed_classes BYTEA NOT NULL,
    offered_classes BYTEA NOT NULL,
    modules_next_instance_id BIGINT NOT NULL,
    defense_enabled INTEGER NOT NULL,
    defense_auto_acquire INTEGER NOT NULL,
    defense_aim_x BYTEA NOT NULL,
    defense_aim_y BYTEA NOT NULL,
    defense_aim_z BYTEA NOT NULL,
    defense_definition_index INTEGER NOT NULL,
    defense_energy_demand BYTEA NOT NULL,
    defense_triggered INTEGER NOT NULL,
    defense_charge BYTEA NOT NULL,
    defense_cooldown_remaining BYTEA NOT NULL,
    defense_ammo BIGINT NOT NULL,
    defense_module_instance_id BIGINT,
    defense_definition_id TEXT,
    PRIMARY KEY (save_id, numeric_sector_id, station_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id)
        REFERENCES inactive_sector_state(save_id, numeric_sector_id)
);
CREATE TABLE inactive_sector_station_modules (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    station_ordinal INTEGER NOT NULL,
    module_ordinal INTEGER NOT NULL,
    instance_id BIGINT NOT NULL,
    definition_id TEXT NOT NULL,
    hull BYTEA NOT NULL,
    active INTEGER NOT NULL,
    repair_enabled INTEGER NOT NULL,
    prod_recipe_id TEXT,
    prod_running INTEGER NOT NULL,
    prod_enabled INTEGER NOT NULL,
    prod_progress_seconds BYTEA NOT NULL,
    prod_energy_invested BYTEA NOT NULL,
    prod_completed INTEGER NOT NULL,
    prod_pending_reported INTEGER NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, station_ordinal, module_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id, station_ordinal)
        REFERENCES inactive_sector_stations(save_id, numeric_sector_id, station_ordinal)
);
CREATE TABLE inactive_sector_station_module_cargo (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    station_ordinal INTEGER NOT NULL,
    module_ordinal INTEGER NOT NULL,
    stack_kind TEXT NOT NULL,
    stack_ordinal INTEGER NOT NULL,
    cargo_id TEXT NOT NULL,
    quantity BYTEA NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, station_ordinal, module_ordinal, stack_kind, stack_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id, station_ordinal, module_ordinal)
        REFERENCES inactive_sector_station_modules(save_id, numeric_sector_id, station_ordinal, module_ordinal)
);
CREATE TABLE inactive_sector_npcs (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    class_id TEXT NOT NULL DEFAULT 'standard',
    pos_x BYTEA NOT NULL,
    pos_y BYTEA NOT NULL,
    pos_z BYTEA NOT NULL,
    vel_x BYTEA NOT NULL,
    vel_y BYTEA NOT NULL,
    vel_z BYTEA NOT NULL,
    yaw BYTEA NOT NULL,
    pitch BYTEA NOT NULL,
    active INTEGER NOT NULL,
    wp0_x BYTEA NOT NULL,
    wp0_y BYTEA NOT NULL,
    wp0_z BYTEA NOT NULL,
    wp1_x BYTEA NOT NULL,
    wp1_y BYTEA NOT NULL,
    wp1_z BYTEA NOT NULL,
    target_index INTEGER NOT NULL,
    arrival_radius BYTEA NOT NULL,
    hull BYTEA NOT NULL,
    propulsion_supply_ratio BYTEA NOT NULL,
    last_propulsion_demand BYTEA NOT NULL,
    energy_stored BYTEA NOT NULL,
    energy_capacity BYTEA NOT NULL,
    energy_rate BYTEA NOT NULL,
    cargo_volume_capacity BYTEA NOT NULL,
    cargo_mass_capacity BYTEA NOT NULL,
    modules_next_instance_id BIGINT NOT NULL,
    trader_home_sector INTEGER,
    trader_sell_sector INTEGER,
    trader_cargo_id TEXT,
    trader_quantity BYTEA,
    trader_phase INTEGER,
    trader_arrival_radius BYTEA,
    trader_speed BYTEA,
    miner_home_sector INTEGER,
    miner_sell_sector INTEGER,
    miner_asteroid_id INTEGER,
    miner_phase INTEGER,
    miner_mining_range BYTEA,
    miner_standoff_distance BYTEA,
    miner_arrival_radius BYTEA,
    miner_speed BYTEA,
    miner_full_threshold BYTEA,
    miner_charge_seconds BYTEA,
    miner_pulse_seconds BYTEA,
    miner_yield_per_pulse BYTEA,
    miner_ore_buffer BYTEA,
    PRIMARY KEY (save_id, numeric_sector_id, npc_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id)
        REFERENCES inactive_sector_state(save_id, numeric_sector_id)
);
CREATE TABLE inactive_sector_npc_modules (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    is_stowed INTEGER NOT NULL,
    module_ordinal INTEGER NOT NULL,
    installed_index INTEGER NOT NULL,
    instance_id BIGINT NOT NULL,
    definition_id TEXT NOT NULL,
    slot_kind TEXT NOT NULL,
    slot_ordinal INTEGER NOT NULL,
    hull BYTEA NOT NULL,
    active INTEGER NOT NULL,
    hp_definition_index INTEGER,
    hp_module_instance_id BIGINT,
    hp_aim_x BYTEA,
    hp_aim_y BYTEA,
    hp_aim_z BYTEA,
    hp_auto_acquire INTEGER,
    hp_enabled INTEGER,
    hp_triggered INTEGER,
    hp_charge BYTEA,
    hp_cooldown_remaining BYTEA,
    hp_ammo BIGINT,
    PRIMARY KEY (save_id, numeric_sector_id, npc_ordinal, is_stowed, module_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id, npc_ordinal)
        REFERENCES inactive_sector_npcs(save_id, numeric_sector_id, npc_ordinal)
);
CREATE TABLE inactive_sector_npc_hardpoints (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    npc_ordinal INTEGER NOT NULL,
    hardpoint_ordinal INTEGER NOT NULL,
    definition_index INTEGER NOT NULL,
    module_instance_id BIGINT,
    aim_x BYTEA NOT NULL,
    aim_y BYTEA NOT NULL,
    aim_z BYTEA NOT NULL,
    auto_acquire INTEGER NOT NULL,
    enabled INTEGER NOT NULL,
    triggered INTEGER NOT NULL,
    charge BYTEA NOT NULL,
    cooldown_remaining BYTEA NOT NULL,
    ammo BIGINT NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, npc_ordinal, hardpoint_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id, npc_ordinal)
        REFERENCES inactive_sector_npcs(save_id, numeric_sector_id, npc_ordinal)
);
CREATE TABLE inactive_sector_asteroids (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    asteroid_id INTEGER NOT NULL,
    pos_x BYTEA NOT NULL,
    pos_y BYTEA NOT NULL,
    pos_z BYTEA NOT NULL,
    radius BYTEA NOT NULL,
    ore_remaining BYTEA NOT NULL,
    ore_max BYTEA NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, asteroid_id),
    FOREIGN KEY (save_id, numeric_sector_id)
        REFERENCES inactive_sector_state(save_id, numeric_sector_id)
);
CREATE TABLE sector_asteroids (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    asteroid_id INTEGER NOT NULL,
    pos_x BYTEA NOT NULL,
    pos_y BYTEA NOT NULL,
    pos_z BYTEA NOT NULL,
    radius BYTEA NOT NULL,
    ore_remaining BYTEA NOT NULL,
    ore_max BYTEA NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, asteroid_id)
);
CREATE TABLE npc_miner_state (
    entity_id TEXT PRIMARY KEY REFERENCES entities(entity_id),
    home_sector INTEGER NOT NULL,
    sell_sector INTEGER NOT NULL,
    asteroid_id INTEGER NOT NULL,
    phase INTEGER NOT NULL,
    mining_range BYTEA NOT NULL,
    standoff_distance BYTEA NOT NULL,
    arrival_radius BYTEA NOT NULL,
    speed BYTEA NOT NULL,
    full_threshold BYTEA NOT NULL,
    charge_seconds BYTEA NOT NULL,
    pulse_seconds BYTEA NOT NULL,
    yield_per_pulse BYTEA NOT NULL,
    ore_buffer BYTEA NOT NULL
);
CREATE TABLE inactive_sector_cargo_stacks (
    save_id TEXT NOT NULL REFERENCES save_meta(save_id),
    numeric_sector_id INTEGER NOT NULL,
    owner_kind TEXT NOT NULL,
    owner_ordinal INTEGER NOT NULL,
    stack_ordinal INTEGER NOT NULL,
    cargo_id TEXT NOT NULL,
    quantity BYTEA NOT NULL,
    PRIMARY KEY (save_id, numeric_sector_id, owner_kind, owner_ordinal, stack_ordinal),
    FOREIGN KEY (save_id, numeric_sector_id)
        REFERENCES inactive_sector_state(save_id, numeric_sector_id)
);
