//! Verify the exact UTF-8 catalog payload before accepting any file hashes.
use crate::{extensions, store};
use p256::ecdsa::{Signature, VerifyingKey, signature::Verifier};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    io::{Read, Write},
    path::Path,
};
pub const OFFICIAL: &str = "ersinkoc/RustBar";
const INVALID: &str = "Publisher verification failed";
pub type Receipts = BTreeMap<String, String>;
type Result<T> = std::result::Result<T, &'static str>;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Index {
    publisher: String,
    pub revision: u64,
    pub files: Receipts,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    payload: String,
    signature: String,
}
fn decode<const N: usize>(hex: &str) -> Result<[u8; N]> {
    if hex.len() != N * 2 || !hex.is_ascii() {
        return Err(INVALID);
    }
    let mut bytes = [0; N];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).map_err(|_| INVALID)?
    }
    Ok(bytes)
}
pub(crate) fn authenticated(bytes: &[u8]) -> Result<String> {
    if bytes.len() > crate::extensions::LIMIT {
        return Err(INVALID);
    }
    let e: Envelope = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    let key = VerifyingKey::from_sec1_bytes(&decode::<65>(
        include_str!("../examples/publisher.hex").trim(),
    )?)
    .map_err(|_| INVALID)?;
    let signature = Signature::from_slice(&decode::<64>(&e.signature)?).map_err(|_| INVALID)?;
    key.verify(e.payload.as_bytes(), &signature)
        .map_err(|_| INVALID)?;
    Ok(e.payload)
}
pub fn verify(bytes: &[u8], floor: u64) -> Result<Index> {
    let index: Index = serde_json::from_str(&authenticated(bytes)?).map_err(|_| INVALID)?;
    if index.publisher != OFFICIAL
        || index.revision < floor.max(1)
        || index.files.is_empty()
        || index.files.len() > 64
        || index
            .files
            .iter()
            .any(|(name, d)| store::split(name).is_none() || decode::<32>(d).is_err())
    {
        return Err(INVALID);
    }
    Ok(index)
}
impl Index {
    pub fn check(&self, name: &str, data: &[u8]) -> Result<()> {
        if self.files.get(name) != Some(&extensions::digest(data)) {
            return Err(INVALID);
        }
        Ok(())
    }
}
pub fn download(floor: u64) -> Result<Index> {
    verify(
        &store::get(&format!(
            "https://raw.githubusercontent.com/{OFFICIAL}/main/examples/catalog.json"
        ))?,
        floor,
    )
}
fn matches_file(path: &Path, expected: &str) -> bool {
    let mut bytes = Vec::new();
    path.symlink_metadata()
        .is_ok_and(|m| m.is_file() && m.len() <= extensions::LIMIT as u64)
        && std::fs::File::open(path)
            .and_then(|f| f.take(extensions::LIMIT as u64 + 1).read_to_end(&mut bytes))
            .is_ok()
        && extensions::digest(&bytes) == expected
}
fn replace(path: &Path, expected: &str, bytes: &[u8]) -> Result<()> {
    let temp = path.with_extension(format!(
        "{}.{}.tmp",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|_| "Install failed")?;
    let result = f.write_all(bytes).and_then(|_| f.sync_all());
    drop(f);
    if result.is_ok() && matches_file(path, expected) && std::fs::rename(&temp, path).is_ok() {
        return Ok(());
    }
    let _ = std::fs::remove_file(temp);
    Err("Local changes preserved")
}
fn archive_path(dir: &Path, name: &str, hash: &str) -> Result<std::path::PathBuf> {
    if store::split(name).is_none() || decode::<32>(hash).is_err() {
        return Err(INVALID);
    }
    Ok(dir.join(".versions").join(name).join(hash))
}
fn save_snapshot(dir: &Path, name: &str, hash: &str) -> Result<()> {
    let path = archive_path(dir, name, hash)?;
    if matches_file(&path, hash) {
        return Ok(());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(dir.join(name))
        .and_then(|f| f.take(extensions::LIMIT as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| "Local changes preserved")?;
    if bytes.len() > extensions::LIMIT || extensions::digest(&bytes) != hash {
        return Err("Local changes preserved");
    }
    let folder = path.parent().ok_or(INVALID)?;
    std::fs::create_dir_all(folder).map_err(|_| "Install failed")?;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)
        .map_err(|_| "Snapshot unavailable")?;
    if f.write_all(&bytes).and_then(|_| f.sync_all()).is_err() {
        drop(f);
        let _ = std::fs::remove_file(&path);
        return Err("Install failed");
    }
    Ok(())
}
pub fn restore(dir: &Path, name: &str, current: &str, wanted: &str) -> Result<()> {
    let source = archive_path(dir, name, wanted)?;
    if wanted == current || !matches_file(&source, wanted) {
        return Err("Snapshot unavailable");
    }
    let path = dir.join(name);
    if !matches_file(&path, current) {
        return Err("Local changes preserved");
    }
    let mut bytes = vec![];
    std::fs::File::open(&source)
        .and_then(|f| f.take(extensions::LIMIT as u64 + 1).read_to_end(&mut bytes))
        .map_err(|_| "Snapshot unavailable")?;
    if extensions::digest(&bytes) != wanted {
        return Err(INVALID);
    }
    store::inspect(name, bytes.clone(), OFFICIAL.into())?;
    save_snapshot(dir, name, current)?;
    replace(&path, current, &bytes)
}
pub fn discard(dir: &Path, name: &str, hash: &str) {
    if let Ok(path) = archive_path(dir, name, hash)
        && matches_file(&path, hash)
    {
        let _ = std::fs::remove_file(path);
    }
}
#[derive(Default)]
pub struct Updates {
    pub installed: Receipts,
    pub blocked: usize,
}
pub fn apply(
    dir: &Path,
    index: &Index,
    receipts: &Receipts,
    fetch: impl Fn(&str) -> Result<Vec<u8>>,
) -> Updates {
    let mut result = Updates::default();
    for (name, hash) in &index.files {
        let Some(old) = receipts.get(name) else {
            continue;
        };
        if hash == old {
            continue;
        }
        let path = dir.join(name);
        let update = || {
            if !matches_file(&path, old) {
                return Err("Local changes preserved");
            }
            let bytes = fetch(name)?;
            index.check(name, &bytes)?;
            store::inspect(name, bytes.clone(), OFFICIAL.into())?;
            save_snapshot(dir, name, old)?;
            replace(&path, old, &bytes)
        };
        if update().is_ok() {
            result.installed.insert(name.clone(), hash.clone());
        } else {
            result.blocked += 1
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    const CATALOG: &[u8] = include_bytes!("../examples/catalog.json");
    #[test]
    fn rejects_tampering_and_rollback() {
        let index = verify(CATALOG, 0).unwrap();
        assert!(verify(CATALOG, index.revision + 1).is_err());
        let changed = String::from_utf8_lossy(CATALOG).replace("load-meter", "fake-meter");
        assert!(verify(changed.as_bytes(), 0).is_err());
        assert!(
            index
                .check(
                    "headroom.wasm",
                    include_bytes!("../examples/plugins/peak-load.wasm")
                )
                .is_err()
        );
    }
    #[test]
    fn updates_only_unchanged_owned_files() {
        let index = verify(CATALOG, 0).unwrap();
        let dir = std::env::temp_dir().join(format!(
            "rustbar-signed-{}-{}",
            std::process::id(),
            index.revision
        ));
        std::fs::create_dir(&dir).unwrap();
        let name = "headroom.wasm";
        let path = dir.join(name);
        let old = include_bytes!("../examples/plugins/load-meter.wasm");
        let new = include_bytes!("../examples/plugins/headroom.wasm");
        let receipts = Receipts::from([(name.into(), extensions::digest(old))]);
        std::fs::write(&path, old).unwrap();
        assert_eq!(
            apply(&dir, &index, &receipts, |_| Ok(old.to_vec())).blocked,
            1
        );
        assert_eq!(std::fs::read(&path).unwrap(), old);
        let result = apply(&dir, &index, &receipts, |_| Ok(new.to_vec()));
        assert_eq!(result.installed.len(), 1);
        assert_eq!(std::fs::read(&path).unwrap(), new);
        assert_eq!(apply(&dir, &index, &receipts, |_| panic!()).blocked, 1);
        assert_eq!(
            apply(&dir, &index, &result.installed, |_| panic!()).blocked,
            0
        );
        let older = extensions::digest(old);
        let latest = extensions::digest(new);
        assert!(restore(&dir, "../headroom.wasm", &latest, &older).is_err());
        assert!(restore(&dir, name, &latest, "bad").is_err());
        restore(&dir, name, &latest, &older).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), old);
        restore(&dir, name, &older, &latest).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), new);
        let archive = archive_path(&dir, name, &older).unwrap();
        std::fs::write(&archive, b"changed").unwrap();
        assert!(restore(&dir, name, &latest, &older).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), new);
        std::fs::remove_file(archive).unwrap();
        discard(&dir, name, &latest);
        std::fs::remove_dir(dir.join(".versions").join(name)).unwrap();
        std::fs::remove_dir(dir.join(".versions")).unwrap();
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap()
    }
}
