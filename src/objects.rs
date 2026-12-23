use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};

fn calculate_hash(data: &[u8]) -> String {
    Sha256::digest(data)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

pub fn write_object(content: &[u8]) -> anyhow::Result<String> {
    write_object_with_type("blob", content)
}

pub fn write_object_with_type(
    object_type: &str,
    content: &[u8],
) -> anyhow::Result<String> {
    let header = format!("{object_type} {}\0", content.len());

    let mut object_data = header.into_bytes();
    object_data.extend_from_slice(content);

    let hash = calculate_hash(&object_data);

    let root = crate::repository::find_root()?;

    let object_dir = root
        .join(".minivcs/objects")
        .join(&hash[..2]);

    let object_path = object_dir.join(&hash[2..]);

    if object_path.exists() {
        return Ok(hash);
    }

    fs::create_dir_all(&object_dir)?;

    let file = fs::File::create(&object_path)?;
    let mut encoder = ZlibEncoder::new(file, Compression::default());

    encoder.write_all(&object_data)?;
    encoder.finish()?;

    Ok(hash)
}

pub fn read_object(hash: &str) -> anyhow::Result<(String, Vec<u8>)> {
    if hash.len() != 64 || !hash.chars().all(|c| c.is_ascii_hexdigit()) {
        anyhow::bail!("Invalid object hash.");
    }

    let root = crate::repository::find_root()?;

    let object_path = root
        .join(".minivcs/objects")
        .join(&hash[..2])
        .join(&hash[2..]);

    let file = fs::File::open(object_path)?;

    let mut decoder = ZlibDecoder::new(file);
    let mut object_data = Vec::new();

    decoder.read_to_end(&mut object_data)?;

    if calculate_hash(&object_data) != hash {
        anyhow::bail!("Object integrity check failed.");
    }

    let separator = object_data
        .iter()
        .position(|byte| *byte == 0)
        .ok_or_else(|| anyhow::anyhow!("Invalid object header."))?;

    let header = std::str::from_utf8(&object_data[..separator])?;

    let (object_type, size) = header
        .split_once(' ')
        .ok_or_else(|| anyhow::anyhow!("Invalid object header."))?;

    let content = object_data[separator + 1..].to_vec();

    if size.parse::<usize>()? != content.len() {
        anyhow::bail!("Object size mismatch.");
    }

    Ok((object_type.to_string(), content))
}

pub fn calculate_blob_hash(content: &[u8]) -> String {
    let header = format!("blob {}\0", content.len());

    let mut object_data = header.into_bytes();
    object_data.extend_from_slice(content);

    calculate_hash(&object_data)
}