use std::fs;
use std::path::Path;

pub fn write_posts_file(file_path: &str, contents: &[u8]) -> Result<(), String> {
    let path = Path::new(file_path);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create data directory: {e}"))?;
    }

    // below line will create the file if not exist then write into it
    // if already exist then write into it what the content is assed
    fs::write(path, contents).map_err(|e| format!("Failed to write in {file_path}: {e}"))
}
