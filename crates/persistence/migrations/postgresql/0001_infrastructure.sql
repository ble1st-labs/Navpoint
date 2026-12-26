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
CREATE TABLE world_registry (
    world_id TEXT PRIMARY KEY,
    database_name TEXT NOT NULL UNIQUE,
    world_status TEXT NOT NULL,
    schema_version INTEGER NOT NULL,
    content_package_id TEXT NOT NULL,
    content_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL
);
CREATE TABLE transfer_manifest (
    transfer_id TEXT PRIMARY KEY,
    source_slot TEXT NOT NULL,
    target_world_id TEXT NOT NULL REFERENCES world_registry(world_id),
    source_schema_version INTEGER NOT NULL,
    target_schema_version INTEGER NOT NULL,
    content_hash TEXT NOT NULL,
    export_hash TEXT NOT NULL,
    status TEXT NOT NULL,
    error TEXT
);
