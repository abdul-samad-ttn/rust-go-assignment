use axum::{Router, routing::get};

async fn health_check() -> &'static str {
    "ok"
}

async fn fetch_posts_handler() -> &'static str {
    "fetch posts"
}

pub fn register_routes(router: Router) -> Router {
    router
        .route("/health", get(health_check))
        .route("/fetch", get(fetch_posts_handler))
}
