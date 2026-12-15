mod error;

use std::error::Error;
use std::process::ExitCode;
use std::str::FromStr;
use axum::Router;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::response::Redirect;
use axum::routing::get;
use sqlx::SqlitePool;
use sqlx::migrate::Migrator;
use sqlx::sqlite::SqliteConnectOptions;

use crate::error::StartupError;

const BIND_ADDR: &str = "127.0.0.1:8080";

static MIGRATOR: Migrator = sqlx::migrate!();

/// Shared handler state. `SqlitePool` is already reference-counted, so cloning is cheap.
#[derive(Clone)]
struct AppState {
    pool: SqlitePool,
}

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
    if let Err(err) = dotenvy::dotenv()
        && !err.not_found()
    {
        return Err(StartupError::Dotenv(err));
    }

    let db_url = std::env::var("DATABASE_URL").map_err(StartupError::MissingDatabaseUrl)?;
    let pool = connect_db(&db_url).await?;
    MIGRATOR.run(&pool).await?;

    let app = Router::new()
        .route("/", get(|| async { "Hello, world!" }))
        .route("/{slug}", get(redirect_to))
        .with_state(AppState { pool });

    let listener = tokio::net::TcpListener::bind(BIND_ADDR)
        .await
        .map_err(|err| StartupError::Bind(BIND_ADDR, err))?;

    axum::serve(listener, app).await.map_err(StartupError::Serve)
}

/// Opens the SQLite database at `db_url`, creating the file if it doesn't exist.
async fn connect_db(db_url: &str) -> Result<SqlitePool, StartupError> {
    let options = SqliteConnectOptions::from_str(db_url)
        .map_err(StartupError::DbConnect)?
        .create_if_missing(true);

    SqlitePool::connect_with(options)
        .await
        .map_err(StartupError::DbConnect)
}

async fn redirect_to(
    Path(slug): Path<String>,
    State(state): State<AppState>,
) -> Result<Redirect, (StatusCode, String)> {
    let link = sqlx::query!("SELECT destination FROM links WHERE slug = $1", slug)
        .fetch_optional(&state.pool)
        .await
        .map_err(|err| {
            eprintln!("db error looking up slug {slug}: {err}");
            (StatusCode::INTERNAL_SERVER_ERROR, "internal error".to_string())
        })?;

    match link {
        Some(link) => Ok(Redirect::temporary(&link.destination)),
        None => Err((StatusCode::NOT_FOUND, format!("slug {slug} not found"))),
    }
}
