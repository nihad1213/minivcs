use flate2::write::ZlibEncoder;
use flate2::Compression;
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;

pub fn write_object(content: &[u8]) -> anyhow::Result<String> {
    let header = format!("blob {}\0", content.len());

    let mut object_data = header.into_bytes();
    object_data.extend_from_slice(content);

    let digest = Sha256::digest(&object_data);

    let hash = digest
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();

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