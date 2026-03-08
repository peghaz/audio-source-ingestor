mod bootstrap;
mod settings;
mod wiring;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "audio-platform")]
struct Cli {
    /// Port to listen on
    #[arg(long, default_value_t = 8080)]
    port: u16,

    /// Path to a TOML config file
    #[arg(long)]
    config: Option<String>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let (settings, state) = bootstrap::bootstrap(cli.config.as_deref())?;

    let port = cli.port.max(settings.port);
    let app = api::build_router(state);

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", port)).await?;
    tracing::info!(port, "starting server");

    axum::serve(listener, app).await?;
    Ok(())
}
