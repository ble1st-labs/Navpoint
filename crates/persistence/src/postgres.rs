use crate::schema::{MIGRATION_ID, SCHEMA_VERSION, sha256_hex};
use crate::{PersistenceError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostgresDatabaseRole {
    Content,
    Save,
    Infrastructure,
}

impl PostgresDatabaseRole {
    pub fn migration_sql(self) -> &'static str {
        match self {
            Self::Content => include_str!("../migrations/postgresql/0001_content.sql"),
            Self::Save => include_str!("../migrations/postgresql/0001_save.sql"),
            Self::Infrastructure => {
                include_str!("../migrations/postgresql/0001_infrastructure.sql")
            }
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub struct PostgresConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub user: String,
    pub password: Option<String>,
    pub application_name: String,
}

impl core::fmt::Debug for PostgresConfig {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("PostgresConfig")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("database", &self.database)
            .field("user", &self.user)
            .field("password", &self.password.as_ref().map(|_| "<redacted>"))
            .field("application_name", &self.application_name)
            .finish()
    }
}

impl Default for PostgresConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 5432,
            database: "navpoint_content".to_string(),
            user: "navpoint".to_string(),
            password: None,
            application_name: "navpoint-persistence".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct PostgresAdapter {
    config: PostgresConfig,
}

impl PostgresAdapter {
    pub fn new(config: PostgresConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &PostgresConfig {
        &self.config
    }

    /// The only network entry point.  It is never called by `SqlitePersistence`
    /// or by default-feature builds and must remain an explicit backend action.
    pub fn connect_explicit(&self) -> Result<::postgres::Client> {
        let mut config = ::postgres::Config::new();
        config
            .host(&self.config.host)
            .port(self.config.port)
            .dbname(&self.config.database)
            .user(&self.config.user)
            .application_name(&self.config.application_name);
        if let Some(password) = &self.config.password {
            config.password(password);
        }
        config
            .connect(::postgres::NoTls)
            .map_err(PersistenceError::from)
    }

    /// Apply the selected versioned baseline to an explicitly supplied client.
    /// No runtime test against PostgreSQL is implied by compiling this method.
    pub fn migrate(
        &self,
        client: &mut ::postgres::Client,
        role: PostgresDatabaseRole,
    ) -> Result<()> {
        let sql = role.migration_sql();
        let schema_hash = sha256_hex(sql.as_bytes());
        let existing = client.query_one(
            "SELECT COUNT(*) FROM information_schema.tables WHERE table_schema = current_schema() AND table_name = 'persistence_migrations'",
            &[],
        )?;
        let count = existing.get::<_, i64>(0);
        if count == 0 {
            let mut transaction = client.transaction()?;
            transaction.batch_execute(sql)?;
            transaction.execute(
                "INSERT INTO persistence_migrations(version, migration_id, schema_hash) VALUES ($1, $2, $3)",
                &[&SCHEMA_VERSION, &MIGRATION_ID, &schema_hash],
            )?;
            transaction.commit()?;
            return Ok(());
        }
        let row = client.query_opt(
            "SELECT schema_hash FROM persistence_migrations WHERE version = $1 AND migration_id = $2",
            &[&SCHEMA_VERSION, &MIGRATION_ID],
        )?;
        let stored = row.map(|row| row.get::<_, String>(0)).ok_or_else(|| {
            PersistenceError::Migration("PostgreSQL baseline metadata is missing".to_string())
        })?;
        if stored != schema_hash {
            return Err(PersistenceError::Migration(
                "PostgreSQL migration checksum differs from this binary".to_string(),
            ));
        }
        Ok(())
    }
}
