// `/fetch` orchestration lives here: threads, reqwest, channels, merge, file write (Steps 3.3–3.5).
// Axum calls this from `routes.rs`; keeping it out of `main` avoids a growing entry file.

async pub fn fetch_posts_handler() {
    println!("Created a fetch posts handle functions")
}
