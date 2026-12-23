use serde::{Deserialize, Serialize};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::index::{self, IndexEntry};

#[derive(Debug, Serialize, Deserialize)]
pub struct Commit {
    pub message: String,
    pub timestamp: u64,
    pub parent: Option<String>,
    pub files: Vec<IndexEntry>,
}

pub fn create(message: &str) -> anyhow::Result<()> {
    if message.trim().is_empty() {
        anyhow::bail!("Commit message cannot be empty.");
    }

    let root = crate::repository::find_root()?;

    let mut entries = index::load_index(&root)?;

    if entries.is_empty() {
        anyhow::bail!("Nothing to commit. The index is empty.");
    }

    entries.sort_by(|a, b| a.path.cmp(&b.path));

    let head_path = root.join(".minivcs/HEAD");
    let head_content = fs::read_to_string(head_path)?;

    let reference = head_content
        .trim()
        .strip_prefix("ref: ")
        .ok_or_else(|| anyhow::anyhow!("Invalid HEAD reference."))?;

    if !reference.starts_with("refs/heads/") {
        anyhow::bail!("Detached HEAD is not supported yet.");
    }

    let branch_path = root.join(".minivcs").join(reference);

    if !branch_path.starts_with(root.join(".minivcs/refs/heads")) {
        anyhow::bail!("Invalid branch reference.");
    }

    let parent_content = fs::read_to_string(&branch_path)?;
    let parent = match parent_content.trim() {
        "" => None,
        hash => Some(hash.to_string()),
    };

    if let Some(parent_hash) = &parent {
        let (object_type, content) =
            crate::objects::read_object(parent_hash)?;

        if object_type != "commit" {
            anyhow::bail!("Parent object is not a commit.");
        }

        let previous_commit: Commit = serde_json::from_slice(&content)?;

        let mut previous_files = previous_commit.files;
        previous_files.sort_by(|a, b| a.path.cmp(&b.path));

        if previous_files == entries {
            anyhow::bail!("Nothing to commit. No changes detected.");
        }
    }

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_secs();

    let commit = Commit {
        message: message.to_string(),
        timestamp,
        parent,
        files: entries,
    };

    let content = serde_json::to_vec_pretty(&commit)?;

    let commit_hash =
        crate::objects::write_object_with_type("commit", &content)?;

    fs::write(&branch_path, &commit_hash)?;

    println!("[{}] {}", &commit_hash[..7], message);

    Ok(())
}

pub fn log() -> anyhow::Result<()> {
    let root = crate::repository::find_root()?;

    let head_path = root.join(".minivcs/HEAD");
    let head_content = fs::read_to_string(head_path)?;

    let reference = head_content
        .trim()
        .strip_prefix("ref: ")
        .ok_or_else(|| anyhow::anyhow!("Invalid HEAD reference."))?;

    let branch_path = root.join(".minivcs").join(reference);

    let mut current_hash = fs::read_to_string(branch_path)?
        .trim()
        .to_string();

    if current_hash.is_empty() {
        println!("No commits yet.");
        return Ok(());
    }

    println!("Commit history:\n");

    loop {
        let (object_type, content) =
            crate::objects::read_object(&current_hash)?;

        if object_type != "commit" {
            anyhow::bail!("Invalid commit object.");
        }

        let commit: Commit = serde_json::from_slice(&content)?;

        println!("commit {}", current_hash);
        println!("Date:   {}", commit.timestamp);
        println!("Message: {}\n", commit.message);

        match commit.parent {
            Some(parent_hash) => current_hash = parent_hash,
            None => break,
        }
    }

    Ok(())
}