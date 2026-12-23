use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

#[derive(Debug, Serialize, Deserialize, Clone, PartialEq, Eq)]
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
    let root = crate::repository::find_root()?.canonicalize()?;

    let file_path = Path::new(path).canonicalize()?;

    let relative_path = file_path
        .strip_prefix(&root)
        .map_err(|_| anyhow::anyhow!("Cannot add files outside the repository."))?;

    if !file_path.is_file() {
        anyhow::bail!("Only files can be added at this stage.");
    }

    if relative_path
        .components()
        .any(|component| component.as_os_str() == ".minivcs")
    {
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

pub fn status() -> anyhow::Result<()> {
    let root = crate::repository::find_root()?.canonicalize()?;

    let entries = load_index(&root)?;

    let index_map: HashMap<String, String> = entries
        .iter()
        .map(|entry| (entry.path.clone(), entry.hash.clone()))
        .collect();

    let head_path = root.join(".minivcs/HEAD");
    let head_content = fs::read_to_string(head_path)?;

    let reference = head_content
        .trim()
        .strip_prefix("ref: ")
        .ok_or_else(|| anyhow::anyhow!("Invalid HEAD reference."))?;

    let branch_path = root.join(".minivcs").join(reference);

    let parent_hash = fs::read_to_string(branch_path)?
        .trim()
        .to_string();

    let mut head_map: HashMap<String, String> = HashMap::new();

    if !parent_hash.is_empty() {
        let (object_type, content) =
            crate::objects::read_object(&parent_hash)?;

        if object_type != "commit" {
            anyhow::bail!("Invalid commit object.");
        }

        let commit: crate::commit::Commit =
            serde_json::from_slice(&content)?;

        head_map = commit
            .files
            .into_iter()
            .map(|entry| (entry.path, entry.hash))
            .collect();
    }

    let mut staged_added = Vec::new();
    let mut staged_modified = Vec::new();
    let mut staged_deleted = Vec::new();

    for (path, hash) in &index_map {
        match head_map.get(path) {
            None => staged_added.push(path.clone()),

            Some(old_hash) if old_hash != hash => {
                staged_modified.push(path.clone());
            }

            _ => {}
        }
    }

    for path in head_map.keys() {
        if !index_map.contains_key(path) {
            staged_deleted.push(path.clone());
        }
    }

    let mut unstaged_modified = Vec::new();
    let mut deleted = Vec::new();
    let mut untracked = Vec::new();

    for (path, expected_hash) in &index_map {
        let file_path = root.join(path);

        if !file_path.is_file() {
            deleted.push(path.clone());
            continue;
        }

        let content = fs::read(&file_path)?;

        let current_hash =
            crate::objects::calculate_blob_hash(&content);

        if &current_hash != expected_hash {
            unstaged_modified.push(path.clone());
        }
    }

    for entry in WalkDir::new(&root)
        .into_iter()
        .filter_entry(|entry| entry.file_name() != ".minivcs")
    {
        let entry = entry?;

        if !entry.file_type().is_file() {
            continue;
        }

        let relative_path = entry
            .path()
            .strip_prefix(&root)?
            .to_string_lossy()
            .replace('\\', "/");

        if !index_map.contains_key(&relative_path) {
            untracked.push(relative_path);
        }
    }

    staged_added.sort();
    staged_modified.sort();
    staged_deleted.sort();
    unstaged_modified.sort();
    deleted.sort();
    untracked.sort();

    println!("Repository: {}", root.display());

    if !staged_added.is_empty()
        || !staged_modified.is_empty()
        || !staged_deleted.is_empty()
    {
        println!("\nChanges to be committed:");

        for path in &staged_added {
            println!("  added: {path}");
        }

        for path in &staged_modified {
            println!("  modified: {path}");
        }

        for path in &staged_deleted {
            println!("  deleted: {path}");
        }
    }

    if !unstaged_modified.is_empty() || !deleted.is_empty() {
        println!("\nChanges not staged for commit:");

        for path in &unstaged_modified {
            println!("  modified: {path}");
        }

        for path in &deleted {
            println!("  deleted: {path}");
        }
    }

    if !untracked.is_empty() {
        println!("\nUntracked files:");

        for path in &untracked {
            println!("  {path}");
        }
    }

    if staged_added.is_empty()
        && staged_modified.is_empty()
        && staged_deleted.is_empty()
        && unstaged_modified.is_empty()
        && deleted.is_empty()
        && untracked.is_empty()
    {
        println!("\nNothing to commit, working tree clean.");
    }

    Ok(())
}


pub fn remove(path: &str) -> anyhow::Result<()> {
    let root = crate::repository::find_root()?.canonicalize()?;

    let file_path = Path::new(path).canonicalize()?;

    let relative_path = file_path
        .strip_prefix(&root)
        .map_err(|_| anyhow::anyhow!("Cannot remove files outside the repository."))?;

    if !file_path.is_file() {
        anyhow::bail!("Only files can be removed at this stage.");
    }

    if relative_path
        .components()
        .any(|component| component.as_os_str() == ".minivcs")
    {
        anyhow::bail!("Cannot remove MiniVCS internal files.");
    }

    let relative_path = relative_path
        .to_string_lossy()
        .replace('\\', "/");

    let mut entries = load_index(&root)?;

    let original_len = entries.len();

    entries.retain(|entry| entry.path != relative_path);

    if entries.len() == original_len {
        anyhow::bail!("File is not tracked by MiniVCS.");
    }

    fs::remove_file(&file_path)?;

    save_index(&root, &entries)?;

    println!("Removed: {relative_path}");

    Ok(())
}
