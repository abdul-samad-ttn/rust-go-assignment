use axum::Router;

mod constants;
use constants::SERVER_URL;

fn create_app() -> Router {
    let mut router = Router::new();
    router
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    // println!("Hello world")
    let app = create_app();

    let listener = tokio::net::TcpListener::bind(SERVER_URL)
        .await
        .expect("failed to start server");

    println!("Server start on {}", SERVER_URL);

    axum::serve(listener, app).await.expect("axum serv failed.");
}
