use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Serialize, Deserialize)]
pub struct IndexEntry {
    pub path: String,
    pub hash: String,
}

pub fn load_index(root: &Path) -> anyhow::Result<Vec<IndexEntry>> {
    let index_path = root.join(".minivcs/index");

    if !index_path.exists() {
        return Ok(Vec::new());
    }

    let content = fs::read_to_string(index_path)?;
    let entries: Vec<IndexEntry> = serde_json::from_str(&content)?;

    Ok(entries)
}

pub fn save_index(root: &Path, entries: &[IndexEntry]) -> anyhow::Result<()> {
    let index_path = root.join(".minivcs/index");

    let content = serde_json::to_string_pretty(entries)?;

    fs::write(index_path, content)?;

    Ok(())
}

pub fn add(path: &str) -> anyhow::Result<()> {
    let root = crate::repository::find_root()?;
    let root = root.canonicalize()?;

    let file_path = Path::new(path).canonicalize()?;

    let relative_path = file_path
        .strip_prefix(&root)
        .map_err(|_| anyhow::anyhow!("Cannot add files outside the repository."))?;

    if !file_path.is_file() {
        anyhow::bail!("Only files can be added at this stage.");
    }

    if relative_path.components().any(|component| component.as_os_str() == ".minivcs") {
        anyhow::bail!("Cannot add MiniVCS internal files.");
    }
    
    let content = fs::read(&file_path)?;

    let hash = crate::objects::write_object(&content)?;

    let mut entries = load_index(&root)?;

    let relative_path = relative_path.to_string_lossy().replace('\\', "/");

    if let Some(entry) = entries.iter_mut().find(|entry| entry.path == relative_path) {
        entry.hash = hash;
    } else {
        entries.push(IndexEntry {
            path: relative_path.clone(),
            hash,
        });
    }

    save_index(&root, &entries)?;

    println!("Added: {relative_path}");

    Ok(())
}