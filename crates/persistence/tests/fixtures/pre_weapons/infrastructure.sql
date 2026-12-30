PRAGMA foreign_keys=OFF;
BEGIN TRANSACTION;
CREATE TABLE persistence_migrations (
    version INTEGER PRIMARY KEY,
    migration_id TEXT NOT NULL UNIQUE,
    schema_hash TEXT NOT NULL
);
INSERT INTO persistence_migrations VALUES(1,'0001_er_foundation','2c301d8c77f8e15716fd755bfb3ea094bc177ed968e678e7d4041d56496e8a9c');
CREATE TABLE persistence_table_status (
    table_name TEXT PRIMARY KEY,
    implementation_status TEXT NOT NULL,
    evidence TEXT NOT NULL
);
INSERT INTO persistence_table_status VALUES('content_package_manifest','implemented_metadata','Pinned package identity and SHA-256; not concept content');
INSERT INTO persistence_table_status VALUES('world_registry','future_empty','Documented schema foundation only; no seed or runtime repository');
INSERT INTO persistence_table_status VALUES('transfer_manifest','future_empty','Documented schema foundation only; no seed or runtime repository');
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
INSERT INTO content_package_manifest VALUES('navpoint-m2-sqlite',1,'navpoint-m2','ad33f28552daad93610bbbfe731edb89589fce7f411f8e54d4ac0cddcf2f0dad','sqlite/1','implemented_m2','active','navpoint_simulation::definitions@0.1.0');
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
COMMIT;
PRAGMA user_version=1;
