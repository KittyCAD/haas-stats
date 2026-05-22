use std::sync::Arc;

use dropshot::{Body, HttpError, Path, RequestContext, endpoint};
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
