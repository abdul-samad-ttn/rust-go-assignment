use axum::Router;

// Shared config (bind address, upstream URLs) — one place to change ports/paths (R-2, D-2).
mod constants;
use constants::SERVER_URL;

// HTTP path → handler wiring only; keeps main focused on starting the server.
mod routes;
use routes::register_routes;

// `mod` here registers the folder with the compiler (via each folder’s `mod.rs`).
// Handler, model, util code can then be imported anywhere as `crate::handlers::…` / `crate::models::…`.
mod handlers;
mod models;
mod util;

fn create_app() -> Router {
    let router = Router::new();
    // `register_routes` takes ownership of `router` and returns the chained router; do not use `router` again after the call.
    register_routes(router)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let app = create_app();

    let listener = tokio::net::TcpListener::bind(SERVER_URL)
        .await
        .expect("failed to start server");

    println!("Server start on {}", SERVER_URL);

    axum::serve(listener, app).await.expect("axum serv failed.");
}
