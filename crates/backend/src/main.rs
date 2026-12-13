//! HTTP shell of the Halite II website backend: drives the pure core, serves
//! the API, and delivers the static frontend build.

mod mapping;
mod routes;
mod session;

use std::path::{Path, PathBuf};

use clap::{Arg, Command, value_parser};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

use routes::AppState;

#[tokio::main]
async fn main() {
    let ResourcePaths {
        airesources,
        frontend_dist,
    } = parse_args();

    check_directory(&airesources, "airesources");
    check_directory(&frontend_dist, "frontend dist");

    tracing_subscriber::fmt().with_max_level(Level::INFO).init();

    tracing::info!(path = %airesources.display(), "using airesources directory");
    tracing::info!(path = %frontend_dist.display(), "using frontend dist directory");

    let state = AppState {
        sessions: session::new_store(),
        airesources,
    };

    let static_files =
        ServeDir::new(&frontend_dist).fallback(ServeFile::new(frontend_dist.join("index.html")));

    let app = routes::router(state).fallback_service(static_files).layer(
        TraceLayer::new_for_http()
            .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
            .on_response(DefaultOnResponse::new().level(Level::INFO)),
    );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("failed to bind 0.0.0.0:3000");

    tracing::info!("listening on http://0.0.0.0:3000");
    axum::serve(listener, app).await.expect("server failed");
}

/// Paths of the resources the backend serves.
#[derive(Debug)]
struct ResourcePaths {
    airesources: PathBuf,
    frontend_dist: PathBuf,
}

/// Parses the required `--airesources` and `--frontend-dist` options.
fn parse_args() -> ResourcePaths {
    let mut matches = Command::new("halite-backend")
        .version(env!("CARGO_PKG_VERSION"))
        .about("HTTP backend serving the Halite II competition website")
        .arg(
            Arg::new("airesources")
                .long("airesources")
                .value_name("DIR")
                .help("Directory containing the AI resources and starter kits")
                .required(true)
                .value_parser(value_parser!(PathBuf)),
        )
        .arg(
            Arg::new("frontend")
                .long("frontend")
                .value_name("DIR")
                .help("Directory containing the built frontend")
                .required(true)
                .value_parser(value_parser!(PathBuf)),
        )
        .get_matches();

    ResourcePaths {
        airesources: matches
            .remove_one::<PathBuf>("airesources")
            .expect("clap enforces required argument `airesources`"),
        frontend_dist: matches
            .remove_one::<PathBuf>("frontend")
            .expect("clap enforces required argument `frontend`"),
    }
}

/// Fails with a clear message when a required resource directory is missing.
fn check_directory(path: &Path, description: &str) {
    if !path.is_dir() {
        eprintln!(
            "error: {description} directory `{}` does not exist",
            path.display()
        );
        std::process::exit(2);
    }
}
