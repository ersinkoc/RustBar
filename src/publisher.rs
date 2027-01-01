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
    #[serde(skip)]
    pub signer: String,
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
// Catalog trust ships with the application. Network data cannot introduce a key.
// A revocation overrides every authorization for that identity and public key.
#[derive(Clone, Copy)]
struct Pin<'a> {
    publisher: &'a str,
    public: &'a str,
    first: u64,
    last: u64,
    revoked: bool,
}
const CATALOG_PINS: &[Pin<'static>] = &[Pin {
    publisher: OFFICIAL,
    public: include_str!("../examples/publisher.hex"),
    first: 1,
    last: u64::MAX,
    revoked: false,
}];

#[derive(Deserialize)]
struct Identity {
    publisher: String,
    revision: u64,
}

fn authenticate_catalog(
    bytes: &[u8],
    expected: &str,
    pins: &[Pin<'_>],
) -> Result<(String, String)> {
    for pin in pins
        .iter()
        .filter(|pin| pin.publisher == expected && !pin.revoked)
    {
        let key = pin.public.trim();
        if pins.iter().any(|other| {
            other.public.trim().eq_ignore_ascii_case(key)
                && (other.revoked || other.publisher != expected)
        }) {
            continue;
        }
        let Ok(payload) = authenticated_with(bytes, key) else {
            continue;
        };
        let identity: Identity = serde_json::from_str(&payload).map_err(|_| INVALID)?;
        if identity.publisher != expected {
            return Err(INVALID);
        }
        if identity.revision > 0 && (pin.first..=pin.last).contains(&identity.revision) {
            return Ok((payload, extensions::digest(&decode::<65>(key)?)));
        }
    }
    Err(INVALID)
}
pub(crate) fn authenticated(bytes: &[u8]) -> Result<String> {
    authenticate_catalog(bytes, OFFICIAL, CATALOG_PINS).map(|p| p.0)
}
pub(crate) fn authenticated_with(bytes: &[u8], public: &str) -> Result<String> {
    if bytes.len() > crate::extensions::LIMIT {
        return Err(INVALID);
    }
    let e: Envelope = serde_json::from_slice(bytes).map_err(|_| INVALID)?;
    let key = VerifyingKey::from_sec1_bytes(&decode::<65>(public.trim())?).map_err(|_| INVALID)?;
    let signature = Signature::from_slice(&decode::<64>(&e.signature)?).map_err(|_| INVALID)?;
    key.verify(e.payload.as_bytes(), &signature)
        .map_err(|_| INVALID)?;
    Ok(e.payload)
}
pub fn verify(bytes: &[u8], floor: u64) -> Result<Index> {
    let (payload, signer) = authenticate_catalog(bytes, OFFICIAL, CATALOG_PINS)?;
    let mut index: Index = serde_json::from_str(&payload).map_err(|_| INVALID)?;
    index.signer = signer;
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
pub(crate) fn matches_file(path: &Path, expected: &str) -> bool {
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
    let root = dir.join(".versions");
    let archive = root.join(name);
    if [dir, root.as_path(), archive.as_path()]
        .into_iter()
        .any(|p| {
            p.symlink_metadata()
                .is_ok_and(|m| !m.is_dir() || m.is_symlink())
        })
    {
        return Err(INVALID);
    }
    Ok(archive.join(hash))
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
    publish_new(&path, &bytes)
}
// Write a complete file off to the side. MoveFileW never replaces a competing file.
fn publish_new(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::MoveFileW;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp = path.with_extension(format!("{}-{stamp}.tmp", std::process::id()));
    let mut file = std::fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)
        .map_err(|_| "Snapshot unavailable")?;
    let result = file.write_all(bytes).and_then(|_| file.sync_all());
    drop(file);
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    if result.is_ok() && unsafe { MoveFileW(wide(&tmp).as_ptr(), wide(path).as_ptr()) } != 0 {
        return Ok(());
    }
    let _ = std::fs::remove_file(tmp);
    Err("Snapshot unavailable")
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
    install(dir, name, current, &bytes, true)
}
pub fn discard(dir: &Path, name: &str, hash: &str) {
    if let Ok(path) = archive_path(dir, name, hash)
        && matches_file(&path, hash)
    {
        let _ = std::fs::remove_file(path);
    }
}

#[derive(serde::Serialize, Deserialize)]
struct Pending {
    old: String,
    new: String,
    rollback: bool,
}
fn journal(dir: &Path, name: &str, hash: &str) -> Result<std::path::PathBuf> {
    Ok(archive_path(dir, name, hash)?.with_file_name("pending.json"))
}
fn begin(dir: &Path, name: &str, old: &str, new: &str, rollback: bool) -> Result<()> {
    let path = journal(dir, name, old)?;
    if !matches!(path.try_exists(), Ok(false)) {
        return Err("Snapshot unavailable");
    }
    let bytes = serde_json::to_vec(&Pending {
        old: old.into(),
        new: new.into(),
        rollback,
    })
    .map_err(|_| INVALID)?;
    publish_new(&path, &bytes)
}
fn install(dir: &Path, name: &str, old: &str, bytes: &[u8], rollback: bool) -> Result<()> {
    save_snapshot(dir, name, old)?;
    begin(dir, name, old, &extensions::digest(bytes), rollback)?;
    let result = replace(&dir.join(name), old, bytes);
    if result.is_err()
        && matches_file(&dir.join(name), old)
        && let Ok(path) = journal(dir, name, old)
    {
        let _ = std::fs::remove_file(path);
    }
    result
}
fn pending(dir: &Path, name: &str, receipt: &str) -> Option<(std::path::PathBuf, Pending)> {
    let path = journal(dir, name, receipt).ok()?;
    let meta = path.symlink_metadata().ok()?;
    if !meta.is_file() || meta.len() > 512 {
        return None;
    }
    let tx: Pending = serde_json::from_slice(&std::fs::read(&path).ok()?).ok()?;
    decode::<32>(&tx.old).ok()?;
    decode::<32>(&tx.new).ok()?;
    Some((path, tx))
}
// A settings write may race a background install. Only acknowledge the new receipt.
pub fn acknowledge(dir: &Path, receipts: &Receipts) {
    for (name, hash) in receipts {
        if let Some((path, tx)) = pending(dir, name, hash)
            && tx.new == *hash
            && matches_file(&dir.join(name), hash)
        {
            let _ = std::fs::remove_file(path);
        }
    }
}
pub fn recover(dir: &Path, prefs: &mut crate::settings::Settings) -> bool {
    let mut changed = false;
    for (name, hash) in prefs.store_receipts.clone() {
        let Some((path, tx)) = pending(dir, &name, &hash) else {
            continue;
        };
        if hash == tx.old && matches_file(&dir.join(&name), &tx.old) {
            let _ = std::fs::remove_file(path);
        } else if hash == tx.old
            && matches_file(&dir.join(&name), &tx.new)
            && archive_path(dir, &name, &tx.old).is_ok_and(|p| matches_file(&p, &tx.old))
        {
            if tx.rollback {
                prefs.held_widgets.insert(name.clone());
            }
            prefs.record_widget(Some(dir), name, tx.new);
            changed = true;
        }
    }
    changed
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
            install(dir, name, old, &bytes, false)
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
    #[ignore = "Creates seven local widget builds in a new disposable profile for the packaged UI"]
    fn history_fixture() {
        let dir = crate::boards::folder().unwrap();
        let marker =
            std::env::var("RUSTBAR_HISTORY_FIXTURE").expect("Use scripts/test-history.ps1");
        assert_eq!(dir, Path::new(&marker).join("RustBar/plugins"));
        assert!(
            Path::new(&marker)
                .file_name()
                .unwrap()
                .to_string_lossy()
                .starts_with("RustBar-History-")
        );
        assert!(!dir.exists());
        std::fs::create_dir_all(&dir).unwrap();
        let name = "headroom.wasm";
        let key = extensions::key("headroom");
        let mut prefs = crate::settings::Settings {
            motion: false,
            ..Default::default()
        };
        let mut hashes = Vec::new();
        for revision in 0..=6u8 {
            let mut data = include_bytes!("../examples/plugins/headroom.wasm").to_vec();
            // The custom section changes the digest without changing any guest instructions.
            data.extend([0, 3, 1, b'v', revision]);
            let digest = extensions::digest(&data);
            hashes.push(digest.clone());
            if revision == 0 {
                std::fs::write(dir.join(name), &data).unwrap();
                prefs.store_receipts.insert(name.into(), digest.clone());
            } else {
                let index = Index {
                    signer: String::new(),
                    publisher: OFFICIAL.into(),
                    revision: revision.into(),
                    files: Receipts::from([(name.into(), digest.clone())]),
                };
                let updates = apply(&dir, &index, &prefs.store_receipts, |_| Ok(data.clone()));
                assert_eq!(updates.installed.get(name), Some(&digest));
                prefs.record_widget(Some(&dir), name.into(), digest.clone());
                assert!(!prefs.wasm_grants.contains_key(&key));
            }
            prefs.disabled_plugins.retain(|v| v != &key);
            prefs.wasm_grants.insert(key.clone(), digest);
            prefs.save().unwrap();
        }
        assert_eq!(
            prefs.versions[name],
            hashes[1..6].iter().rev().cloned().collect::<Vec<_>>()
        );
        assert!(!archive_path(&dir, name, &hashes[0]).unwrap().exists());
        std::fs::write(
            Path::new(&marker).join("fixture.json"),
            serde_json::to_vec(&hashes).unwrap(),
        )
        .unwrap();
    }
    #[test]
    fn publisher_revocation_overrides_pins() {
        let official = CATALOG_PINS[0];
        let current = verify(CATALOG, 0).unwrap().revision;
        let unknown = Pin {
            public: include_str!("../packaging/update-public.hex"),
            ..official
        };
        assert!(authenticate_catalog(CATALOG, OFFICIAL, &[unknown]).is_err());
        assert!(authenticate_catalog(CATALOG, "other/project", CATALOG_PINS).is_err());
        assert!(
            authenticate_catalog(
                CATALOG,
                OFFICIAL,
                &[
                    official,
                    Pin {
                        revoked: true,
                        ..official
                    }
                ]
            )
            .is_err()
        );
        assert!(
            authenticate_catalog(
                CATALOG,
                OFFICIAL,
                &[
                    Pin {
                        publisher: "other/project",
                        ..official
                    },
                    official
                ]
            )
            .is_err()
        );
        assert!(
            authenticate_catalog(
                CATALOG,
                OFFICIAL,
                &[Pin {
                    first: current + 1,
                    ..official
                }]
            )
            .is_err()
        );
        assert!(
            authenticate_catalog(
                CATALOG,
                OFFICIAL,
                &[
                    Pin {
                        last: current,
                        ..official
                    },
                    Pin {
                        first: current + 1,
                        ..unknown
                    }
                ]
            )
            .is_ok()
        );
    }
    #[test]
    fn independent_catalog_rollover() {
        use p256::ecdsa::{SigningKey, signature::Signer};
        let signed = |seed: u8, revision: u64| {
            // Public fixtures only. No package or production trust root uses these keys.
            let signer = SigningKey::from_slice(&[seed; 32]).unwrap();
            let key = signer.verifying_key().to_sec1_point(false);
            let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
            let payload =
                serde_json::json!({"publisher":"studio/widgets","revision":revision}).to_string();
            let sig: Signature = signer.sign(payload.as_bytes());
            let bytes = serde_json::to_vec(
                &serde_json::json!({"payload":payload,"signature":hex(&sig.to_bytes())}),
            )
            .unwrap();
            (hex(key.as_bytes()), bytes)
        };
        let (first, a) = signed(7, 4);
        let (second, b) = signed(8, 5);
        let (_, late) = signed(7, 5);
        let (_, early) = signed(8, 4);
        let owner = "studio/widgets";
        let old = Pin {
            publisher: owner,
            public: &first,
            first: 1,
            last: 4,
            revoked: false,
        };
        let new = Pin {
            public: &second,
            first: 5,
            last: u64::MAX,
            ..old
        };
        let pins = [old, new, CATALOG_PINS[0]];
        assert!(authenticate_catalog(CATALOG, OFFICIAL, &pins).is_ok());
        assert!(authenticate_catalog(&a, owner, &pins).is_ok());
        assert!(authenticate_catalog(&b, owner, &pins).is_ok());
        assert!(authenticate_catalog(&late, owner, &pins).is_err());
        assert!(authenticate_catalog(&early, owner, &pins).is_err());
        assert!(authenticate_catalog(&b, OFFICIAL, &pins).is_err());
        assert!(
            authenticate_catalog(
                &a,
                owner,
                &[
                    Pin {
                        revoked: true,
                        ..old
                    },
                    new
                ]
            )
            .is_err()
        );
        assert!(
            authenticate_catalog(
                &b,
                owner,
                &[
                    Pin {
                        revoked: true,
                        ..old
                    },
                    new
                ]
            )
            .is_ok()
        );
    }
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
    fn restart_at_widget_commit_boundaries() {
        use crate::settings::Settings;
        let name = "widget.wasm";
        let a = b"old";
        let b = b"replacement";
        let old = extensions::digest(a);
        let new = extensions::digest(b);
        for stage in 0..5 {
            let dir =
                std::env::temp_dir().join(format!("rb-restart-{}-{stage}", std::process::id()));
            std::fs::create_dir(&dir).unwrap();
            let path = dir.join(name);
            std::fs::write(&path, a).unwrap();
            let mut s = Settings::default();
            s.store_receipts.insert(name.into(), old.clone());
            s.wasm_grants.insert(extensions::key("widget"), old.clone());
            save_snapshot(&dir, name, &old).unwrap();
            let backup = archive_path(&dir, name, &old).unwrap();
            assert!(publish_new(&backup, b"different").is_err());
            assert!(matches_file(&backup, &old));
            if stage >= 1 {
                begin(&dir, name, &old, &new, true).unwrap()
            }
            if stage >= 2 {
                replace(&path, &old, b).unwrap()
            }
            if stage == 3 {
                s.record_widget(Some(&dir), name.into(), new.clone());
                s.held_widgets.insert(name.into());
            }
            if stage == 4 {
                std::fs::write(&path, b"user edit").unwrap()
            }
            let mut s: Settings = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
            assert_eq!(recover(&dir, &mut s), stage == 2);
            acknowledge(&dir, &s.store_receipts);
            assert!(!recover(&dir, &mut s));
            if stage == 4 {
                assert_eq!(std::fs::read(path).unwrap(), b"user edit");
                assert_eq!(s.store_receipts[name], old)
            } else {
                assert!(!journal(&dir, name, &old).unwrap().exists());
                assert!(matches_file(&path, &s.store_receipts[name]));
                if stage >= 2 {
                    assert!(s.held_widgets.contains(name));
                    assert!(s.wasm_grants.is_empty());
                    assert_eq!(s.versions[name], vec![old.clone()]);
                }
            }
            std::fs::remove_dir_all(&dir).unwrap()
        }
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
        acknowledge(&dir, &result.installed);
        restore(&dir, name, &latest, &older).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), old);
        acknowledge(&dir, &receipts);
        restore(&dir, name, &older, &latest).unwrap();
        acknowledge(&dir, &result.installed);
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
