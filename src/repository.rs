
use std::fs;
use std::path::Path;

pub fn init() -> anyhow::Result<()> {
    let repo_path = Path::new(".minivcs");

    if repo_path.exists() {
        println!("Repository already exists.");
        return Ok(());
    }

    fs::create_dir_all(".minivcs/objects")?;
    fs::create_dir_all(".minivcs/refs/heads")?;

    fs::write(
        ".minivcs/HEAD",
        "ref: refs/heads/main"
    )?;

    fs::write(".minivcs/index", "[]")?;

    fs::write(".minivcs/refs/heads/main", "")?;

    println!("Initialized empty MiniVCS repository.");

    Ok(())
}
