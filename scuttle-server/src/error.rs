use thiserror::Error;

/// Errors that can stop the server before it starts serving requests.
#[derive(Debug, Error)]
pub enum StartupError {
    #[error("failed to load .env file")]
    Dotenv(#[source] dotenvy::Error),

    #[error("DATABASE_URL is not set (set it in the environment or a .env file)")]
    MissingDatabaseUrl(#[source] std::env::VarError),

    #[error("failed to connect to the database")]
    DbConnect(#[source] sqlx::Error),

    #[error("failed to run database migrations")]
    Migrate(#[from] sqlx::migrate::MigrateError),

    #[error("failed to bind to {0}")]
    Bind(&'static str, #[source] std::io::Error),

    #[error("server stopped unexpectedly")]
    Serve(#[source] std::io::Error),
}
