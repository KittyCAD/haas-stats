pub mod app;
pub mod context;
pub mod discovery;
pub mod endpoints;
mod supervisor;
mod telemetry;

use std::{fs::File, io::Write, path::Path, sync::Arc};

use anyhow::{Context as _, Result, anyhow};
use dropshot::{ApiDescription, ConfigDropshot, ConfigLogging, ConfigLoggingLevel, HttpServerStarter};

use crate::{config::ServiceConfig, server::context::Context};

const DEFAULT_REQUEST_BODY_MAX_BYTES: usize = 1024 * 1024;

pub fn create_api_description() -> Result<ApiDescription<Arc<Context>>> {
    describe_api(true)
}

fn describe_api(legacy_api: bool) -> Result<ApiDescription<Arc<Context>>> {
    let mut api = ApiDescription::new();

    for endpoint in endpoints::all_endpoints(legacy_api) {
        api.register(endpoint).context("register endpoint")?;
    }

    Ok(api)
}

pub fn get_openapi(api: &mut ApiDescription<Arc<Context>>) -> Result<serde_json::Value> {
    let mut definition = api.openapi(
        "Haas Stats API",
        semver::Version::parse(env!("CARGO_PKG_VERSION")).context("crate version should be valid semver")?,
    );
    definition
        .description("Local Haas MTConnect status service.")
        .contact_url("https://zoo.dev")
        .contact_email("api@zoo.dev")
        .json()
        .map_err(Into::into)
}

pub async fn create_server(
    config: ServiceConfig,
    spec_file: Option<&Path>,
) -> Result<(dropshot::HttpServer<Arc<Context>>, Arc<Context>)> {
    let mut api = describe_api(config.server.legacy_api)?;
    let schema = get_openapi(&mut api)?;

    if let Some(spec_file) = spec_file {
        let mut buffer = File::create(spec_file).context("could not create spec file")?;
        buffer.write_all(serde_json::to_string_pretty(&schema)?.as_bytes())?;
    }

    let context = Arc::new(Context::new(config.clone(), schema)?);

    let logger = ConfigLogging::StderrTerminal {
        level: ConfigLoggingLevel::Info,
    }
    .to_logger("haas-stats")
    .map_err(|error| anyhow!("failed to create logger: {error}"))?;

    let config_dropshot = ConfigDropshot {
        bind_address: config.server.bind_address,
        default_request_body_max_bytes: DEFAULT_REQUEST_BODY_MAX_BYTES,
        default_handler_task_mode: dropshot::HandlerTaskMode::CancelOnDisconnect,
        ..Default::default()
    };

    let server = HttpServerStarter::new(&config_dropshot, api, context.clone(), &logger)
        .map_err(|error| anyhow!("failed to create server: {error}"))?
        .start();

    supervisor::announce_if_configured(&config)?;
    context.start_auto_discovery();
    Ok((server, context))
}

pub async fn server(config: ServiceConfig, spec_file: Option<&Path>) -> Result<()> {
    let (server, _context) = create_server(config, spec_file).await?;
    server.await.map_err(|error| anyhow!("server terminated: {error}"))
}
