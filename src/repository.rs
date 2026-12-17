use std::fs;
use std::path::{Path, PathBuf};

pub fn init() -> anyhow::Result<()> {
    let repo_path = Path::new(".minivcs");

    if repo_path.exists() {
        println!("Repository already exists.");
        return Ok(());
    }

    fs::create_dir_all(".minivcs/objects")?;
    fs::create_dir_all(".minivcs/refs/heads")?;

    fs::write(".minivcs/HEAD", "ref: refs/heads/main")?;
    fs::write(".minivcs/index", "[]")?;
    fs::write(".minivcs/refs/heads/main", "")?;

    println!("Initialized empty MiniVCS repository.");

    Ok(())
}

pub fn find_root() -> anyhow::Result<PathBuf> {
    let current_dir = std::env::current_dir()?;

    for ancestor in current_dir.ancestors() {
        let repository_path = ancestor.join(".minivcs");

        if repository_path.is_dir() {
            return Ok(ancestor.to_path_buf());
        }
    }

    anyhow::bail!("Not a MiniVCS repository.");
}
