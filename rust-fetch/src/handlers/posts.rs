// `/fetch` orchestration lives here: threads, reqwest, channels, merge, file write (Steps 3.3–3.5).
// Axum calls this from `routes.rs`; keeping it out of `main` avoids a growing entry file.
use std::sync::mpsc;
use std::thread;

use axum::Json;
use axum::http::{StatusCode, header};
use serde::Serialize;

use reqwest::blocking::Client;

use crate::models::posts::Post;

// to use constants
use crate::constants::{POST_1_URL, POST_2_URL, POSTS_FILE_PATH};

// utility function to write the posts data into the json file as an array of object
use crate::util::file_system::write_posts_file;

#[derive(Serialize)]
pub struct ErrorBody {
    pub error: String,
}

fn fetch_post_by_id(client: &Client, url: &str, post_id: u64) -> Result<Post, String> {
    // make the api request to fetch the post by id
    // if error then log proper error
    let response = client
        .get(url)
        .send()
        .map_err(|e| format!("Failed to fetch data for posts {post_id}: {e}"))?;

    // check if api responded with success or failure
    // if failed then we need to return error message
    let status = response.status();
    if !status.is_success() {
        return Err(format!("error from posts fetch {}", status));
    }
    // return the response by mapping json to Post structure
    response
        .json::<Post>()
        .map_err(|_| format!("Invalid JSON received"))
}

pub async fn fetch_posts_handler() -> Result<
    (StatusCode, [(header::HeaderName, &'static str); 1], String),
    (StatusCode, Json<ErrorBody>),
> {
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
        // receive the api response through channel and if fail then return bad gateway error
        let msg = rx.recv().map_err(|_| {
            (
                StatusCode::BAD_GATEWAY,
                Json(ErrorBody {
                    error: "failed to collect fetch results from workers.".to_string(),
                }),
            )
        })?;

        // if api responded with post data then add the response into vector
        // if failed then through error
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

    // join the thread into main thread and if fail then return error
    handle_one.join().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: "Fetch worker for posts/1 panicked".to_string(),
            }),
        )
    })?;

    // join the thread into main thread and if fail then return error
    handle_two.join().map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: "Fetch worker for posts/2 panicked.".to_string(),
            }),
        )
    })?;

    let json = serde_json::to_string_pretty(&posts).map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody {
                error: "Failed to encode posts for storage.".to_string(),
            }),
        )
    })?;

    write_posts_file(POSTS_FILE_PATH, json.as_bytes()).map_err(|reason| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ErrorBody { error: reason }),
        )
    })?;

    Ok((
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        json,
    ))
}
