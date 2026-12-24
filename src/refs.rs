use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::commit::Commit;
use crate::index::{self, IndexEntry};

fn validate_branch_name(name: &str) -> anyhow::Result<()> {
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        anyhow::bail!("Invalid branch name.");
    }

    Ok(())
}

fn branch_path(root: &Path, name: &str) -> PathBuf {
    root.join(".minivcs/refs/heads").join(name)
}

fn current_branch(root: &Path) -> anyhow::Result<String> {
    let head = fs::read_to_string(root.join(".minivcs/HEAD"))?;

    let reference = head
        .trim()
        .strip_prefix("ref: refs/heads/")
        .ok_or_else(|| anyhow::anyhow!("Invalid HEAD reference."))?;

    validate_branch_name(reference)?;

    Ok(reference.to_string())
}

fn load_commit_files(hash: &str,) -> anyhow::Result<Vec<IndexEntry>> {
    if hash.is_empty() {
        return Ok(Vec::new());
    }

    let (object_type, content) =
        crate::objects::read_object(hash)?;

    if object_type != "commit" {
        anyhow::bail!("Invalid commit object.");
    }

    let commit: Commit = serde_json::from_slice(&content)?;

    Ok(commit.files)
}

fn validate_repository_path(path: &str) -> anyhow::Result<()> {
    let parsed = Path::new(path);

    if parsed.as_os_str().is_empty()
        || parsed.components().any(|component| {
            !matches!(component, Component::Normal(_))
        })
        || parsed.components().any(|component| {
            component.as_os_str() == ".minivcs"
        })
    {
        anyhow::bail!("Invalid repository file path: {path}");
    }

    Ok(())
}

pub fn branch(name: Option<&str>) -> anyhow::Result<()> {
    let root = crate::repository::find_root()?.canonicalize()?;

    let Some(name) = name else {
        let active_branch = current_branch(&root)?;

        let refs_path = root.join(".minivcs/refs/heads");

        println!("Branches:\n");

        for entry in fs::read_dir(refs_path)? {
            let entry = entry?;

            let branch_name = entry.file_name();
            let branch_name = branch_name.to_string_lossy();

            if branch_name == active_branch {
                println!("* {branch_name}");
            } else {
                println!("  {branch_name}");
            }
        }

        return Ok(());
    };

    validate_branch_name(name)?;

    let new_branch_path = branch_path(&root, name);

    if new_branch_path.exists() {
        anyhow::bail!("Branch already exists: {name}");
    }

    let active_branch = current_branch(&root)?;

    let active_branch_path = branch_path(&root, &active_branch);

    let current_commit = fs::read_to_string(active_branch_path)?;

    fs::write(&new_branch_path, current_commit)?;

    println!("Created branch: {name}");

    Ok(())
}

pub fn checkout(name: &str) -> anyhow::Result<()> {
    let root = crate::repository::find_root()?.canonicalize()?;

    validate_branch_name(name)?;

    let active_branch = current_branch(&root)?;

    if active_branch == name {
        println!("Already on branch: {name}");
        return Ok(());
    }

    let target_branch_path = branch_path(&root, name);

    if !target_branch_path.is_file() {
        anyhow::bail!("Branch does not exist: {name}");
    }

    let active_branch_path = branch_path(&root, &active_branch);

    let current_hash = fs::read_to_string(&active_branch_path)?
        .trim()
        .to_string();

    let target_hash = fs::read_to_string(&target_branch_path)?
        .trim()
        .to_string();

    let current_files = load_commit_files(&current_hash)?;
    let target_files = load_commit_files(&target_hash)?;

    let current_index = index::load_index(&root)?;

    let current_map: HashMap<String, String> = current_files
        .iter()
        .map(|entry| (entry.path.clone(), entry.hash.clone()))
        .collect();

    let index_map: HashMap<String, String> = current_index
        .iter()
        .map(|entry| (entry.path.clone(), entry.hash.clone()))
        .collect();

    if current_map != index_map {
        anyhow::bail!(
            "You have staged changes. Commit or revert them before checkout."
        );
    }

    for entry in &current_index {
        let file_path = root.join(&entry.path);

        if !file_path.is_file() {
            anyhow::bail!(
                "File deleted: {}. Commit or restore it before checkout.",
                entry.path
            );
        }

        let content = fs::read(&file_path)?;

        let current_file_hash =
            crate::objects::calculate_blob_hash(&content);

        if current_file_hash != entry.hash {
            anyhow::bail!(
                "File modified: {}. Commit or revert it before checkout.",
                entry.path
            );
        }
    }

    for entry in &target_files {
        validate_repository_path(&entry.path)?;

        let target_path = root.join(&entry.path);

        if target_path.exists() && !index_map.contains_key(&entry.path) {
            anyhow::bail!(
                "Checkout would overwrite an untracked file: {}",
                entry.path
            );
        }

        for parent in target_path.ancestors().skip(1) {
            if parent == root {
                break;
            }

            if parent.is_file() {
                anyhow::bail!(
                    "Checkout would overwrite an existing file: {}",
                    parent.display()
                );
            }
        }
    }

    let target_map: HashMap<String, String> = target_files
        .iter()
        .map(|entry| (entry.path.clone(), entry.hash.clone()))
        .collect();

    for entry in &current_index {
        if !target_map.contains_key(&entry.path) {
            let file_path = root.join(&entry.path);

            fs::remove_file(&file_path)?;

            let mut parent = file_path.parent();

            while let Some(directory) = parent {
                if directory == root {
                    break;
                }

                if fs::read_dir(directory)?.next().is_none() {
                    fs::remove_dir(directory)?;
                } else {
                    break;
                }

                parent = directory.parent();
            }
        }
    }

    for entry in &target_files {
        let (object_type, content) =
            crate::objects::read_object(&entry.hash)?;

        if object_type != "blob" {
            anyhow::bail!("Invalid blob object.");
        }

        let file_path = root.join(&entry.path);

        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent)?;
        }

        fs::write(file_path, content)?;
    }

    index::save_index(&root, &target_files)?;

    fs::write(
        root.join(".minivcs/HEAD"),
        format!("ref: refs/heads/{name}"),
    )?;

    println!("Switched to branch: {name}");

    Ok(())
}
