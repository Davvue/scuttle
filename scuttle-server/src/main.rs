mod error;

use crate::error::StartupError;
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use std::error::Error;
use std::process::ExitCode;

static MIGRATOR: Migrator = sqlx::migrate!();

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err}");
            let mut source = err.source();
            while let Some(cause) = source {
                eprintln!("  caused by: {cause}");
                source = cause.source();
            }
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), StartupError> {
    if let Err(err) = dotenvy::dotenv() {
        if !err.not_found() {
            return Err(StartupError::Dotenv(err));
        }
    }

    let db_url = std::env::var("DATABASE_URL").map_err(StartupError::MissingDatabaseUrl)?;

    let db_pool = SqlitePool::connect(&db_url)
        .await
        .map_err(StartupError::DbConnect)?;

    MIGRATOR.run(&db_pool).await?;

    Ok(())
}
