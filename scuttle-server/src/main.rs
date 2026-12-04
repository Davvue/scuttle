use std::process::ExitCode;
use sqlx::migrate::Migrator;
use sqlx::SqlitePool;

static MIGRATOR: Migrator = sqlx::migrate!();

#[tokio::main]
async fn main() -> ExitCode {
    // Load .env at runtime (searches the current directory and its parents).
    // A missing file is fine: variables may come from the real environment instead.
    if let Err(err) = dotenvy::dotenv() {
        if !err.not_found() {
            eprintln!("failed to load .env file: {}", err);
            return ExitCode::FAILURE;
        }
    }

    let db_url = match std::env::var("DATABASE_URL") {
        Ok(url) => url,
        Err(_) => {
            eprintln!("DATABASE_URL is not set (set it in the environment or a .env file)");
            return ExitCode::FAILURE;
        }
    };

    let db_pool = match SqlitePool::connect(&db_url).await {
        Ok(pool) => pool,
        Err(err) => {
            eprintln!("db connection failed: {}", err);
            return ExitCode::FAILURE;
        }
    };

    match MIGRATOR.run(&db_pool).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("migrator run failed: {}", err);
            ExitCode::FAILURE
        }
    }
}
