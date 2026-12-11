use std::fs;
use std::path::PathBuf;

pub fn scan(dir: &str) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .map(|e| e.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "cham"))
        .collect();
    paths.sort();
    Ok(paths)
}
