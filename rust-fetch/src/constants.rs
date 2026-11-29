// `&str` constants are valid at compile time; assignment requires listen on 8081 (R-2).
pub const SERVER_URL: &str = "0.0.0.0:8081";

// Two fixed URLs match R-4 / design D-3 (one thread per URL); worker threads can share these without allocation.
pub const POST_1_URL: &str = "https://jsonplaceholder.typicode.com/posts/1";
pub const POST_2_URL: &str = "https://jsonplaceholder.typicode.com/posts/2";

pub const POSTS_FILE_PATH: &str = "data/posts.json";
