use serde::{Deserialize, Serialize};

// Mirrors JSONPlaceholder + on-disk array in `data/posts.json` (D-1); serde maps JSON field names (e.g. `userId`).
#[derive(Debug, Serialize, Deserialize)]
pub struct Post {
    id: u64,
    title: String,
    body: String,
    userId: u64,
}
