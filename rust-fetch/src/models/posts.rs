use serde::{Deserialize, Serialize};

// Mirrors JSONPlaceholder + on-disk array in `data/posts.json` (D-1); serde maps JSON field names (e.g. `userId`).
#[derive(Debug, Serialize, Deserialize)]
pub struct Post {
    pub id: u64,   // post unique id in database
    title: String, // post titile
    body: String,  // post description
    userId: u64,   // post author
}
