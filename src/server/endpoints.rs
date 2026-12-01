use std::{net::Ipv4Addr, sync::Arc};

use dropshot::{ClientErrorStatusCode, HttpError, HttpResponseOk, Path, Query, RequestContext, endpoint};
use http::header;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::{
    error::HaasStatsError,
    machine::MachineDevice,
    models::{
        DiscoveryScanResponse, MachineDevicesResponse, MachineEventsResponse, MachineStatusResponse,
        MachineToolsResponse, MachinesResponse, Pong, TelemetryEventsResponse, TelemetryResponse,
    },
    mtconnect,
    scan::CachedMachine,
    server::{app, context::Context},
};

pub fn all_endpoints(legacy_api: bool) -> impl Iterator<Item = dropshot::ApiEndpoint<Arc<Context>>> {
    let core = [
        app::setup_get.into(),
        app::setup_asset_get.into(),
        get_schema.into(),
        ping.into(),
        telemetry_get.into(),
        telemetry_events_get.into(),
    ];
    let legacy = [
        app::app_get.into(),
        app::app_route_get.into(),
        app::assets_get.into(),
        machines_list.into(),
        discovery_scan.into(),
        machine_devices_get.into(),
        machine_status_get.into(),
        machine_tools_get.into(),
        machine_events_get.into(),
    ];
    core.into_iter()
        .chain(legacy_api.then_some(legacy).into_iter().flatten())
}

#[endpoint {
    method = GET,
    path = "/openapi.json",
    tags = ["meta"],
}]
pub async fn get_schema(rqctx: RequestContext<Arc<Context>>) -> Result<HttpResponseOk<serde_json::Value>, HttpError> {
    Ok(HttpResponseOk(rqctx.context().schema.clone()))
}

#[endpoint {
    method = GET,
    path = "/ping",
    tags = ["meta"],
}]
pub async fn ping(_rqctx: RequestContext<Arc<Context>>) -> Result<HttpResponseOk<Pong>, HttpError> {
    Ok(HttpResponseOk(Pong {
        message: "pong".to_string(),
    }))
}

/// Read the latest collector snapshots for all enrolled machines.
///
/// With a configured read token, send it in the Authorization Bearer header.
/// An unavailable machine may retain its last snapshot. Check availability and
/// last_seen before using that snapshot as live telemetry.
#[endpoint {
    method = GET,
    path = "/v1/telemetry",
    tags = ["telemetry"],
}]
pub async fn telemetry_get(
    rqctx: RequestContext<Arc<Context>>,
) -> Result<HttpResponseOk<TelemetryResponse>, HttpError> {
    authorize_telemetry(&rqctx)?;
    Ok(HttpResponseOk(rqctx.context().telemetry.snapshot().await))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct TelemetryEventsQuery {
    /// Continue after a cursor returned by a previous page.
    pub after: Option<String>,
    /// Page size from 1 to 500. Defaults to 100.
    #[schemars(range(min = 1, max = 500))]
    pub limit: Option<usize>,
}

/// Read observed alarm and cycle transitions from the collector's recent history.
///
/// With a configured read token, send it in the Authorization Bearer header.
/// Without a cursor the response contains the newest page. For subsequent
/// requests, supply next_cursor as after and continue until has_more is false.
/// Check gap for a discontinuity caused by a server restart or expired history.
#[endpoint {
    method = GET,
    path = "/v1/telemetry/events",
    tags = ["telemetry"],
}]
pub async fn telemetry_events_get(
    rqctx: RequestContext<Arc<Context>>,
    query: Query<TelemetryEventsQuery>,
) -> Result<HttpResponseOk<TelemetryEventsResponse>, HttpError> {
    authorize_telemetry(&rqctx)?;
    let query = query.into_inner();
    let limit = query.limit.unwrap_or(100);
    if !(1..=500).contains(&limit) {
        return Err(HttpError::for_bad_request(
            None,
            "limit must be between 1 and 500".to_string(),
        ));
    }
    let response = rqctx
        .context()
        .telemetry
        .events(query.after.as_deref(), limit)
        .await
        .map_err(|error| HttpError::for_bad_request(None, error.to_string()))?;
    Ok(HttpResponseOk(response))
}

fn authorize_telemetry(rqctx: &RequestContext<Arc<Context>>) -> Result<(), HttpError> {
    let provided = rqctx
        .request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    if rqctx
        .context()
        .telemetry
        .allows(rqctx.request.remote_addr().ip(), provided)
    {
        return Ok(());
    }
    let mut error = HttpError::for_client_error(
        None,
        ClientErrorStatusCode::UNAUTHORIZED,
        "telemetry requires a valid bearer token on this listener".to_string(),
    );
    error
        .add_header(header::WWW_AUTHENTICATE, "Bearer")
        .map_err(|error| HttpError::for_internal_error(error.to_string()))?;
    Err(error)
}

#[endpoint {
    method = GET,
    path = "/v1/machines",
    tags = ["machines"],
}]
pub async fn machines_list(rqctx: RequestContext<Arc<Context>>) -> Result<HttpResponseOk<MachinesResponse>, HttpError> {
    let cache = rqctx.context().machines.snapshot().await;
    Ok(HttpResponseOk(MachinesResponse {
        machines: cache.machines,
    }))
}

#[endpoint {
    method = POST,
    path = "/v1/discovery/scan",
    tags = ["discovery"],
}]
pub async fn discovery_scan(
    rqctx: RequestContext<Arc<Context>>,
) -> Result<HttpResponseOk<DiscoveryScanResponse>, HttpError> {
    let context = rqctx.context();
    let report = context
        .machines
        .refresh_now(&context.config)
        .await
        .map_err(HaasStatsError::from)?;
    let cache = context.machines.snapshot().await;

    Ok(HttpResponseOk(DiscoveryScanResponse {
        network: report.network,
        scanned: report.scanned,
        found: report.found.iter().map(CachedMachine::from_scan_machine).collect(),
        machines: cache.machines,
    }))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct MachinePath {
    pub ip: Ipv4Addr,
}

#[derive(Debug, Default, Deserialize, JsonSchema)]
pub struct MachineQuery {
    pub port: Option<u16>,
    pub device: Option<String>,
}

#[endpoint {
    method = GET,
    path = "/v1/machines/{ip}/devices",
    tags = ["machines"],
}]
pub async fn machine_devices_get(
    rqctx: RequestContext<Arc<Context>>,
    path: Path<MachinePath>,
    query: Query<MachineQuery>,
) -> Result<HttpResponseOk<MachineDevicesResponse>, HttpError> {
    let context = rqctx.context();
    let path = path.into_inner();
    let query = query.into_inner();
    let port = query.port.unwrap_or(context.config.haas.port);

    match fetch_machine_devices(context, path.ip, port).await {
        Ok(response) => Ok(HttpResponseOk(response)),
        Err(error) => {
            if let Some(cached) = cached_machine_devices(context, path.ip, port).await {
                return Ok(HttpResponseOk(cached));
            }
            Err(HttpError::from(error))
        }
    }
}

async fn fetch_machine_devices(
    context: &Context,
    ip: Ipv4Addr,
    port: u16,
) -> Result<MachineDevicesResponse, HaasStatsError> {
    let haas = context
        .haas_client(ip.into(), Some(port))
        .map_err(|error| HaasStatsError::MachineUnavailable(error.to_string()))?;
    let body = haas.get("/").await.map_err(HaasStatsError::from)?;
    let xml = String::from_utf8(body).map_err(HaasStatsError::from)?;
    let devices = mtconnect::parse_devices(&xml).map_err(HaasStatsError::from)?;

    Ok(MachineDevicesResponse {
        ip,
        port,
        endpoint: haas.endpoint(),
        devices: devices.devices.devices.into_iter().map(MachineDevice::from).collect(),
    })
}

async fn cached_machine_devices(context: &Context, ip: Ipv4Addr, port: u16) -> Option<MachineDevicesResponse> {
    context
        .machines
        .snapshot()
        .await
        .find(ip, port)
        .map(MachineDevicesResponse::from)
}

#[endpoint {
    method = GET,
    path = "/v1/machines/{ip}/status",
    tags = ["machines"],
}]
pub async fn machine_status_get(
    rqctx: RequestContext<Arc<Context>>,
    path: Path<MachinePath>,
    query: Query<MachineQuery>,
) -> Result<HttpResponseOk<MachineStatusResponse>, HttpError> {
    let context = rqctx.context();
    let path = path.into_inner();
    let query = query.into_inner();
    let haas = context
        .haas_client(path.ip.into(), query.port)
        .map_err(|error| HaasStatsError::MachineUnavailable(error.to_string()))?;
    let device = resolve_device(context, &haas, query.device).await?;
    let current_path = format!("/{device}/current");
    let units = haas.fetch_units(&device).await.ok();
    let body = haas.get(&current_path).await.map_err(HaasStatsError::from)?;
    let xml = String::from_utf8(body).map_err(HaasStatsError::from)?;
    let streams = mtconnect::parse_streams(&xml).map_err(HaasStatsError::from)?;
    let port = query.port.unwrap_or(context.config.haas.port);

    Ok(HttpResponseOk(MachineStatusResponse {
        ip: path.ip,
        port,
        endpoint: haas.endpoint(),
        device: Some(device),
        status: mtconnect::status_report(&streams, units.as_ref()),
    }))
}

#[endpoint {
    method = GET,
    path = "/v1/machines/{ip}/tools",
    tags = ["machines"],
}]
pub async fn machine_tools_get(
    rqctx: RequestContext<Arc<Context>>,
    path: Path<MachinePath>,
    query: Query<MachineQuery>,
) -> Result<HttpResponseOk<MachineToolsResponse>, HttpError> {
    let context = rqctx.context();
    let path = path.into_inner();
    let query = query.into_inner();
    let haas = context
        .haas_client(path.ip.into(), query.port)
        .map_err(|error| HaasStatsError::MachineUnavailable(error.to_string()))?;
    let device = resolve_device(context, &haas, query.device).await?;
    let current_path = format!("/{device}/current");
    let units = haas.fetch_units(&device).await.ok();
    let body = haas.get(&current_path).await.map_err(HaasStatsError::from)?;
    let xml = String::from_utf8(body).map_err(HaasStatsError::from)?;
    let streams = mtconnect::parse_streams(&xml).map_err(HaasStatsError::from)?;
    let port = query.port.unwrap_or(context.config.haas.port);

    Ok(HttpResponseOk(MachineToolsResponse {
        ip: path.ip,
        port,
        endpoint: haas.endpoint(),
        device: Some(device),
        tools: mtconnect::tool_inventory_report(&streams, units.as_ref()),
    }))
}

#[endpoint {
    method = GET,
    path = "/v1/machines/{ip}/events",
    tags = ["machines"],
}]
pub async fn machine_events_get(
    rqctx: RequestContext<Arc<Context>>,
    path: Path<MachinePath>,
    query: Query<MachineQuery>,
) -> Result<HttpResponseOk<MachineEventsResponse>, HttpError> {
    let context = rqctx.context();
    let path = path.into_inner();
    let query = query.into_inner();
    let haas = context
        .haas_client(path.ip.into(), query.port)
        .map_err(|error| HaasStatsError::MachineUnavailable(error.to_string()))?;
    let device = resolve_device(context, &haas, query.device).await?;
    let current_path = format!("/{device}/current");
    let body = haas.get(&current_path).await.map_err(HaasStatsError::from)?;
    let xml = String::from_utf8(body).map_err(HaasStatsError::from)?;
    let streams = mtconnect::parse_streams(&xml).map_err(HaasStatsError::from)?;
    let port = query.port.unwrap_or(context.config.haas.port);

    Ok(HttpResponseOk(MachineEventsResponse {
        ip: path.ip,
        port,
        endpoint: haas.endpoint(),
        device: Some(device),
        events: mtconnect::event_log_report(&streams),
    }))
}

async fn resolve_device(
    context: &Context,
    haas: &crate::haas::HaasClient,
    requested: Option<String>,
) -> Result<String, HaasStatsError> {
    if let Some(device) = requested.or_else(|| context.config.haas.device.clone()) {
        return Ok(device);
    }

    let devices = haas.discover_devices().await.map_err(HaasStatsError::from)?;
    match devices.as_slice() {
        [] => Err(HaasStatsError::InvalidRequest(
            "no devices discovered; pass ?device=".to_string(),
        )),
        [device] => Ok(device.clone()),
        _ => Err(HaasStatsError::InvalidRequest(format!(
            "multiple devices discovered ({devices:?}); pass ?device="
        ))),
    }
}
