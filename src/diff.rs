use similar::TextDiff;
use std::collections::{BTreeSet, HashMap};
use std::fs;

use crate::commit::Commit;
use crate::index::{self, IndexEntry};

fn load_head_files(root: &std::path::Path) -> anyhow::Result<HashMap<String, String>> {
    let head_path = root.join(".minivcs/HEAD");
    let head_content = fs::read_to_string(head_path)?;

    let reference = head_content
        .trim()
        .strip_prefix("ref: ")
        .ok_or_else(|| anyhow::anyhow!("Invalid HEAD reference."))?;

    let branch_path = root.join(".minivcs").join(reference);

    let commit_hash = fs::read_to_string(branch_path)?
        .trim()
        .to_string();

    if commit_hash.is_empty() {
        return Ok(HashMap::new());
    }

    let (object_type, content) =
        crate::objects::read_object(&commit_hash)?;

    if object_type != "commit" {
        anyhow::bail!("Invalid commit object.");
    }

    let commit: Commit = serde_json::from_slice(&content)?;

    let files = commit
        .files
        .into_iter()
        .map(|entry| (entry.path, entry.hash))
        .collect();

    Ok(files)
}

fn read_blob(hash: &str) -> anyhow::Result<Vec<u8>> {
    let (object_type, content) =
        crate::objects::read_object(hash)?;

    if object_type != "blob" {
        anyhow::bail!("Invalid blob object.");
    }

    Ok(content)
}

fn render_diff(path: &str, old: &[u8], new: &[u8]) -> Option<String> {
    let old_content = String::from_utf8_lossy(old);
    let new_content = String::from_utf8_lossy(new);

    if old_content == new_content {
        return None;
    }

    let old_header = format!("a/{path}");
    let new_header = format!("b/{path}");

    let diff = TextDiff::from_lines(
        old_content.as_ref(),
        new_content.as_ref(),
    );

    let output = diff
        .unified_diff()
        .header(&old_header, &new_header)
        .to_string();

    Some(output)
}

fn show_diff_section(
    title: &str,
    diffs: Vec<(String, Vec<u8>, Vec<u8>)>,
) {
    let mut output = Vec::new();

    for (path, old_content, new_content) in diffs {
        if let Some(diff) = render_diff(
            &path,
            &old_content,
            &new_content,
        ) {
            output.push(diff);
        }
    }

    if !output.is_empty() {
        println!("\n{title}:\n");

        for diff in output {
            print!("{diff}");
        }
    }
}

pub fn show() -> anyhow::Result<()> {
    let root = crate::repository::find_root()?.canonicalize()?;

    let entries = index::load_index(&root)?;

    let index_map: HashMap<String, String> = entries
        .iter()
        .map(|entry| (entry.path.clone(), entry.hash.clone()))
        .collect();

    let head_map = load_head_files(&root)?;

    let mut staged_diffs = Vec::new();

    let staged_paths: BTreeSet<String> = head_map
        .keys()
        .chain(index_map.keys())
        .cloned()
        .collect();

    for path in staged_paths {
        let old_content = match head_map.get(&path) {
            Some(hash) => read_blob(hash)?,
            None => Vec::new(),
        };

        let new_content = match index_map.get(&path) {
            Some(hash) => read_blob(hash)?,
            None => Vec::new(),
        };

        staged_diffs.push((
            path,
            old_content,
            new_content,
        ));
    }

    let mut unstaged_diffs = Vec::new();

    for IndexEntry { path, hash } in entries {
        let old_content = read_blob(&hash)?;

        let file_path = root.join(&path);

        let new_content = if file_path.is_file() {
            fs::read(file_path)?
        } else {
            Vec::new()
        };

        unstaged_diffs.push((
            path,
            old_content,
            new_content,
        ));
    }

    show_diff_section(
        "Changes to be committed",
        staged_diffs,
    );

    show_diff_section(
        "Changes not staged for commit",
        unstaged_diffs,
    );

    println!();

    Ok(())
}
