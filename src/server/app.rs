use std::sync::Arc;

use dropshot::{Body, ClientErrorStatusCode, HttpError, Path, RequestContext, endpoint};
use http::{Response, StatusCode, header};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::server::context::Context;

mod app_files {
    include!(concat!(env!("OUT_DIR"), "/app_files.rs"));
}

#[endpoint {
    method = GET,
    path = "/",
    unpublished = true,
}]
pub async fn app_get(_rqctx: RequestContext<Arc<Context>>) -> Result<Response<Body>, HttpError> {
    index_response()
}

#[endpoint {
    method = GET,
    path = "/ui/{path:.*}",
    unpublished = true,
}]
pub async fn app_route_get(
    _rqctx: RequestContext<Arc<Context>>,
    _req_path: Path<AppRoutePath>,
) -> Result<Response<Body>, HttpError> {
    index_response()
}

fn index_response() -> Result<Response<Body>, HttpError> {
    Response::builder()
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .body(Body::with_content(app_files::INDEX_HTML))
        .map_err(Into::into)
}

#[endpoint {
    method = GET,
    path = "/assets/{path:.*}",
    unpublished = true,
}]
pub async fn assets_get(
    _rqctx: RequestContext<Arc<Context>>,
    req_path: Path<AssetPath>,
) -> Result<Response<Body>, HttpError> {
    let req_path = req_path.into_inner().path;

    for &(asset_path, asset_type, asset_content) in app_files::ASSETS {
        if req_path.len() == 1 && req_path[0] == asset_path {
            return Response::builder()
                .header(header::CONTENT_TYPE, asset_type)
                .body(Body::with_content(asset_content))
                .map_err(Into::into);
        }
    }

    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Body::empty())
        .map_err(Into::into)
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AssetPath {
    pub path: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AppRoutePath {
    pub path: Vec<String>,
}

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
