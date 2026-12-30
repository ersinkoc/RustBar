//! Import-free WebAssembly widgets. The host supplies only clock and utilization.
use crate::boards::{self, Plugin};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use wasmi::{Config, Engine, Linker, Module, Store, StoreLimitsBuilder};

pub const LIMIT: usize = 131072;
pub type Grants = BTreeMap<String, String>;
pub fn digest(data: &[u8]) -> String {
    use std::fmt::Write;
    let mut result = String::with_capacity(64);
    for b in Sha256::digest(data) {
        write!(result, "{b:02x}").unwrap()
    }
    result
}
pub fn key(id: &str) -> String {
    format!("plugin/wasm:{id}")
}
fn module(bytes: &[u8]) -> Option<(Engine, Module)> {
    if bytes.len() > LIMIT || !bytes.starts_with(b"\0asm") {
        return None;
    }
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let module = Module::new(&engine, bytes).ok()?;
    use wasmi::{
        ExternType,
        ValType::{I32, I64},
    };
    if module.imports().next().is_some()
        || !matches!(module.get_export("render"),Some(ExternType::Func(f)) if f.params()==[I64,I32,I32]&&f.results()==[I32])
        || !matches!(module.get_export("memory"), Some(ExternType::Memory(_)))
    {
        return None;
    }
    Some((engine, module))
}
pub fn valid(data: &[u8]) -> bool {
    module(data).is_some()
}
fn run(bytes: &[u8], cpu: i32, ram: i32) -> Option<Plugin> {
    let (engine, module) = module(bytes)?;
    let limits = StoreLimitsBuilder::new()
        .memory_size(2 * 1024 * 1024)
        .memories(1)
        .tables(1)
        .table_elements(1024)
        .build();
    let mut store = Store::new(&engine, limits);
    store.limiter(|s| s);
    store.set_fuel(200_000).ok()?;
    let instance = Linker::new(&engine)
        .instantiate_and_start(&mut store, &module)
        .ok()?;
    let render = instance
        .get_typed_func::<(i64, i32, i32), i32>(&store, "render")
        .ok()?;
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs();
    let len = usize::try_from(render.call(&mut store, (seconds as i64, cpu, ram)).ok()?).ok()?;
    if !(1..=16384).contains(&len) {
        return None;
    }
    let offset = if instance.get_export(&store, "rustbar_output").is_some() {
        let pointer = instance
            .get_typed_func::<(), i32>(&store, "rustbar_output")
            .ok()?;
        usize::try_from(pointer.call(&mut store, ()).ok()?).ok()?
    } else {
        0
    };
    let data = instance
        .get_memory(&store, "memory")?
        .data(&store)
        .get(offset..offset.checked_add(len)?)?;
    let p = boards::parse(data)?;
    (p.version == 1 && p.action.is_none()).then_some(p)
}

/// Offline validation uses the production interpreter with synthetic metrics.
pub fn check(path: &std::path::Path) -> bool {
    let Ok(r) = crate::store::local(path) else {
        return false;
    };
    !r.wasm
        || [(-1, 15), (0, 0), (35, 83), (100, 100)]
            .into_iter()
            .all(|(cpu, ram)| run(&r.data, cpu, ram).is_some())
}

#[derive(Default)]
pub struct Scan {
    pub catalog: boards::Catalog,
    pub hashes: Grants,
    pub invalid: usize,
}
pub fn scan(grants: &Grants, cpu: i32, ram: i32) -> Scan {
    let (catalog, invalid) = boards::scan();
    let mut scan = Scan {
        catalog,
        invalid,
        ..Default::default()
    };
    if let Some(dir) = boards::folder() {
        scan.read_modules(&dir, grants, cpu, ram)
    }
    scan
}
impl Scan {
    fn read_modules(&mut self, dir: &std::path::Path, grants: &Grants, cpu: i32, ram: i32) {
        use std::io::Read;
        let Ok(files) = dir.read_dir() else {
            return;
        };
        for f in files.flatten().take(128) {
            let path = f.path();
            if path.extension().is_none_or(|e| e != "wasm")
                || !f.file_type().is_ok_and(|t| t.is_file())
            {
                continue;
            }
            let Some(id) = path
                .file_stem()
                .and_then(|s| s.to_str())
                .filter(|s| crate::plugins::valid_id(s))
            else {
                continue;
            };
            let mut bytes = vec![];
            if std::fs::File::open(&path)
                .and_then(|f| f.take(LIMIT as u64 + 1).read_to_end(&mut bytes))
                .is_err()
                || bytes.len() > LIMIT
            {
                self.invalid += 1;
                continue;
            }
            let key = key(id);
            let hash = digest(&bytes);
            let enabled = grants.get(&key) == Some(&hash);
            let widget = enabled
                .then(|| run(&bytes, cpu, ram))
                .flatten()
                .unwrap_or_else(|| Plugin {
                    title: id.into(),
                    version: 1,
                    value: if enabled { "Error" } else { "WASM" }.into(),
                    detail: hash[..16].into(),
                    source: None,
                    series: vec![],
                    progress: None,
                    action: None,
                });
            self.hashes.insert(key.clone(), hash);
            self.catalog.insert(key, widget);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approval_is_scoped_to_the_reviewed_bytes() {
        let dir = std::env::temp_dir().join(format!(
            "rustbar-review-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let bytes = include_bytes!("../examples/plugins/load-meter.wasm");
        assert_eq!(
            wat::parse_str(include_str!("../examples/load-meter.wat")).unwrap(),
            bytes
        );
        crate::plugins::save_file(&dir, "demo", "wasm", bytes).unwrap();
        let k = key("demo");
        let value = |grants: &Grants| {
            let mut s = Scan::default();
            s.read_modules(&dir, grants, 60, 40);
            s.catalog[&k].value.clone()
        };
        let mut grants = Grants::new();
        assert_eq!(value(&grants), "WASM");
        grants.insert(k.clone(), digest(bytes));
        assert_eq!(value(&grants), "50%");
        let path = dir.join("demo.wasm");
        let changed = wat::parse_str(
            include_str!("../examples/load-meter.wat").replace("Load meter", "Test meter"),
        )
        .unwrap();
        std::fs::write(&path, &changed).unwrap();
        assert_eq!(value(&grants), "WASM");
        grants.insert(k.clone(), digest(&changed));
        assert_eq!(value(&grants), "50%");
        grants.clear();
        assert_eq!(value(&grants), "WASM");
        std::fs::remove_file(path).unwrap();
        std::fs::remove_dir(dir).unwrap()
    }
    #[test]
    fn sdk_widget_runs_in_host() {
        let bytes = include_bytes!("../sdk/pulse.wasm");
        assert!(check(std::path::Path::new("sdk/pulse.wasm")));
        assert_eq!(run(bytes, 32, 68).unwrap().value, "68%");
        assert_eq!(run(bytes, -1, 80).unwrap().progress, Some(80));
        let bad=wat::parse_str(r#"(module (memory (export "memory") 1) (func (export "rustbar_output") (result i32) i32.const 65535) (func (export "render") (param i64 i32 i32) (result i32) i32.const 2))"#).unwrap();
        assert!(run(&bad, 0, 0).is_none());
    }
    #[test]
    fn store_widgets_match_reviewed_sources() {
        for (src, bytes, value) in [
            (
                include_str!("../examples/headroom.wat"),
                include_bytes!("../examples/plugins/headroom.wasm").as_slice(),
                "58%",
            ),
            (
                include_str!("../examples/peak-load.wat"),
                include_bytes!("../examples/plugins/peak-load.wasm").as_slice(),
                "74%",
            ),
        ] {
            assert_eq!(wat::parse_str(src).unwrap(), bytes);
            assert_eq!(run(bytes, 74, 42).unwrap().value, value);
            assert_eq!(run(bytes, 100, 0).unwrap().value, "100%");
        }
    }
    #[test]
    fn runs_meter_and_stops_invalid_guests() {
        let bytes = wat::parse_str(include_str!("../examples/load-meter.wat")).unwrap();
        assert_eq!(run(&bytes, 74, 42).unwrap().value, "58%");
        assert_eq!(run(&bytes, 100, 100).unwrap().value, "100%");
        assert_eq!(run(&bytes, 0, 0).unwrap().value, "00%");
        for code in [
            "loop br 0 end i32.const 0",
            "i32.const -1",
            "i32.const 16385",
            "unreachable",
        ] {
            let bytes=wat::parse_str(format!(r#"(module (memory (export "memory") 1) (func (export "render") (param i64 i32 i32) (result i32) {code}))"#)).unwrap();
            assert!(run(&bytes, 1, 1).is_none());
        }
        let bytes=wat::parse_str(r#"(module (import "host" "exec" (func)) (memory (export "memory") 1) (func (export "render") (param i64 i32 i32) (result i32) i32.const 0))"#).unwrap();
        assert!(!valid(&bytes));
    }
    #[test]
    #[ignore = "Regenerate the portable demo from the reviewed WAT source"]
    fn export_meter() {
        for id in ["load-meter", "headroom", "peak-load"] {
            let data = wat::parse_file(format!("examples/{id}.wat")).unwrap();
            std::fs::write(format!("examples/plugins/{id}.wasm"), data).unwrap()
        }
    }
}
