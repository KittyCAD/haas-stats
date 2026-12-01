use std::sync::Arc;

use dropshot::{Body, ClientErrorStatusCode, HttpError, Path, RequestContext, endpoint};
use http::{Response, header};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::server::context::Context;

#[endpoint {
    method = GET,
    path = "/setup",
    unpublished = true,
}]
pub async fn setup_get(request: RequestContext<Arc<Context>>) -> Result<Response<Body>, HttpError> {
    check_ingress(&request)?;
    let snapshot = request.context().telemetry.snapshot().await;
    let machine_count = snapshot.machines.len();
    let online_count = snapshot.machines.iter().filter(|machine| machine.available).count();
    let html = include_str!("../../haas-stats/ui/setup.html")
        .replace("APP_VERSION", env!("CARGO_PKG_VERSION"))
        .replace("ENROLLED_MACHINES", &machine_count.to_string())
        .replace("ONLINE_MACHINES", &online_count.to_string());
    setup_response("text/html; charset=utf-8", Body::with_content(html))
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetupAssetPath {
    pub asset: String,
}

#[endpoint {
    method = GET,
    path = "/setup/{asset}",
    unpublished = true,
}]
pub async fn setup_asset_get(
    request: RequestContext<Arc<Context>>,
    path: Path<SetupAssetPath>,
) -> Result<Response<Body>, HttpError> {
    check_ingress(&request)?;
    let path = path.into_inner();
    let (content_type, content) = match path.asset.as_str() {
        "app-kit.css" => ("text/css; charset=utf-8", ha_app_ui::STYLESHEET.as_bytes()),
        "app-kit.js" => ("text/javascript; charset=utf-8", ha_app_ui::SCRIPT.as_bytes()),
        "setup.js" => (
            "text/javascript; charset=utf-8",
            include_bytes!("../../haas-stats/ui/setup.js").as_slice(),
        ),
        "setup.css" => (
            "text/css; charset=utf-8",
            include_bytes!("../../haas-stats/ui/setup.css").as_slice(),
        ),
        _ => return Err(HttpError::for_not_found(None, "Asset not found".into())),
    };
    setup_response(content_type, Body::with_content(content))
}

fn check_ingress(request: &RequestContext<Arc<Context>>) -> Result<(), HttpError> {
    let Some(peer) = request.context().config.server.ingress_peer else {
        return Err(HttpError::for_not_found(
            None,
            "Setup is available through Home Assistant".into(),
        ));
    };
    if request.request.remote_addr().ip() != peer {
        return Err(HttpError::for_client_error(
            None,
            ClientErrorStatusCode::FORBIDDEN,
            "Only Supervisor ingress can access setup".into(),
        ));
    }
    Ok(())
}

fn setup_response(content_type: &str, body: Body) -> Result<Response<Body>, HttpError> {
    Response::builder()
        .header(header::CONTENT_TYPE, content_type)
        .header(header::CACHE_CONTROL, "no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(
            header::CONTENT_SECURITY_POLICY,
            "default-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'",
        )
        .body(body)
        .map_err(Into::into)
}
