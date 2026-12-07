use anyhow::{Context, Result};
use dizauth::{
    app::AppState,
    config::{Config, LogFormat},
    transport::http,
};
use tokio::net::TcpListener;
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    let config = Config::from_env()?;
    init_logging(&config)?;

    let listener = TcpListener::bind(config.rest_addr)
        .await
        .with_context(|| format!("failed to bind REST listener at {}", config.rest_addr))?;
    let local_addr = listener
        .local_addr()
        .context("failed to read REST listener address")?;
    let app = http::router(AppState::new());

    info!(%local_addr, "dizauth REST daemon started");
    axum::serve(listener, app)
        .with_graceful_shutdown(wait_for_shutdown())
        .await
        .context("REST server failed")?;
    info!("dizauth daemon stopped");

    Ok(())
}

fn init_logging(config: &Config) -> Result<()> {
    let filter = EnvFilter::try_new(&config.log_filter)
        .with_context(|| format!("invalid DIZAUTH_LOG_FILTER `{}`", config.log_filter))?;

    match config.log_format {
        LogFormat::Json => tracing_subscriber::fmt()
            .with_env_filter(filter)
            .json()
            .try_init()
            .map_err(|error| anyhow::anyhow!(error.to_string()))?,
        LogFormat::Pretty => tracing_subscriber::fmt()
            .with_env_filter(filter)
            .try_init()
            .map_err(|error| anyhow::anyhow!(error.to_string()))?,
    }
    Ok(())
}

async fn wait_for_shutdown() {
    match tokio::signal::ctrl_c().await {
        Ok(()) => info!("shutdown signal received"),
        Err(error) => warn!(%error, "unable to listen for shutdown signal; stopping server"),
    }
}
