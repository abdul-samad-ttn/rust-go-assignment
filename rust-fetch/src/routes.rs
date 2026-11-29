use axum::{Router, routing::get};

// `crate::` starts from main’s module tree — handlers are siblings of routes, not nested under it.
use crate::handlers::posts::fetch_posts_handler;

async fn health_check() -> &'static str {
    "ok"
}

async fn fetch_handler() -> &'static str {
    fetch_posts_handler();
    "fetch posts"
}

// Central place to add routes as the API grows; each `.route` consumes and returns `Router` (chain, don’t reuse old value).
pub fn register_routes(router: Router) -> Router {
    router
        .route("/health", get(health_check))
        .route("/fetch", get(fetch_handler))
}
