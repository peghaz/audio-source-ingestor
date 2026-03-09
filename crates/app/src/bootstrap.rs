use crate::settings::Settings;
use crate::wiring::create_shared_state;

/// Bootstrap the application: load config, init tracing, wire dependencies.
pub fn bootstrap(config_path: Option<&str>) -> anyhow::Result<(Settings, api::SharedState)> {
    observability::init();
    let settings = Settings::load(config_path)?;
    let state = create_shared_state(settings.chunk_duration_ms);
    Ok((settings, state))
}
