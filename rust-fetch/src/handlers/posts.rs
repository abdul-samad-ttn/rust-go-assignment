// `/fetch` orchestration lives here: threads, reqwest, channels, merge, file write (Steps 3.3–3.5).
// Axum calls this from `routes.rs`; keeping it out of `main` avoids a growing entry file.
use std::sync::mpsc;
use std::thread;

use axum::Json;
use axum::http::StatusCode;
use serde::Serialize;

use reqwest::blocking::Client;

use crate::models::posts::Post;

use crate::constants::{POST_1_URL, POST_2_URL};

const DATA_DIR: &str = "data";
const POSTS_FILE_PATH: &str = "data/posts.json";

#[derive(Serialize)]
pub struct ErrorBody {
    pub error: String,
}

fn fetch_post_by_id(client: &Client, url: &str, post_id: u64) -> Result<Post, String> {
    let response = client
        .get(url)
        .send()
        .map_err(|e| format!("Failed to fetch data for posts {post_id}: {e}"))?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!("error from posts fetch {}", status));
    }
    response
        .json::<Post>()
        .map_err(|_| format!("Invalid JSON received"))
}

pub async fn fetch_posts_handler()
-> Result<(StatusCode, Json<Vec<Post>>), (StatusCode, Json<ErrorBody>)> {
    println!("Created a fetch posts handle functions");

    let (tx, rx) = mpsc::channel::<Result<Post, String>>();

    let tx1 = tx.clone();
    let handle_one = thread::spawn(move || {
        let client = Client::new();
        let _ = tx1.send(fetch_post_by_id(&client, POST_1_URL, 1));
    });

    let handle_two = thread::spawn(move || {
        let client = Client::new();
        let _ = tx.send(fetch_post_by_id(&client, POST_2_URL, 2));
    });

    let mut posts = Vec::with_capacity(2);
    for _ in 0..2 {
        let msg = rx.recv().map_err(|_| {
            (
                StatusCode::BAD_GATEWAY,
                Json(ErrorBody {
                    error: "failed to collect fetch results from workers.".to_string(),
                }),
            )
        })?;

        match msg {
            Ok(post) => posts.push(post),
            Err(reason) => {
                let _ = handle_one.join();
                let _ = handle_two.join();
                return Err((StatusCode::BAD_GATEWAY, Json(ErrorBody { error: reason })));
            }
        }
    }

    posts.sort_by_key(|p| p.id);

    handle_one.join().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: "Fetch worker for posts/1 panicked".to_string(),
            }),
        )
    })?;

    handle_two.join().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: "Fetch worker for posts/2 panicked.".to_string(),
            }),
        )
    })?;

    Ok((StatusCode::OK, Json(posts)))
}
