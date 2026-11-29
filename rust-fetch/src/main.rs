use axum::Router;

mod constants;
use constants::SERVER_URL;

mod routes;
use routes::register_routes; // custom function to add routes

fn create_app() -> Router {
    let router = Router::new();
    // our custom function to add url routes into main router;
    let register_routes = register_routes(router);

    // return the final router after all the routes are added
    register_routes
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
