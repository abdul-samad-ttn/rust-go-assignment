// Folder modules need this file so `mod models` in main knows `posts.rs` exists.
// `pub` so other modules (handlers, later fetch logic) can `use crate::models::posts::Post`.
pub mod posts;
