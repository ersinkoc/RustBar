"""Build a test-only renderer copy. Never edit the Cargo registry or shipping manifest."""
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

root = Path(__file__).resolve().parents[1]
meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1",
                                           "--filter-platform", "x86_64-pc-windows-msvc"], cwd=root))
target = Path(meta["target_directory"])
target.mkdir(parents=True, exist_ok=True)
work = Path(tempfile.mkdtemp(prefix="dxgi-probe-", dir=target))
package, = [p for p in meta["packages"] if p["name"] == "gpui_renderer_d3d11"]
assert package["version"] == "0.3.0"
renderer = work / "renderer"
shutil.copytree(Path(package["manifest_path"]).parent, renderer, dirs_exist_ok=True)
for name in ("src", "examples", "assets", "locales", "sdk", "vendor"):
    shutil.copytree(root / name, work / name, dirs_exist_ok=True, ignore=shutil.ignore_patterns("target"))
for name in ("Cargo.toml", "Cargo.lock"):
    shutil.copyfile(root / name, work / name)
manifest = work / "Cargo.toml"
manifest.write_text(manifest.read_text().replace("[package]", "[package]\nautobins = false", 1))
with manifest.open("a") as out:
    out.write('\n[[bin]]\nname = "rustbar-dxgi"\npath = "src/main.rs"\n')
    out.write('\n[patch.crates-io.gpui_renderer_d3d11]\npath = "renderer"\n')
source = renderer / "src/directx_renderer.rs"
text = source.read_text(encoding="utf8")
anchor = 'result.ok().context("Presenting swap chain failed")'
assert text.count(anchor) == 1
probe = """
        if let Some(dir) = std::env::var_os("RUSTBAR_TRACE") {
            use std::io::Write;
            unsafe extern "system" { fn QueryPerformanceCounter(value: *mut i64) -> i32; }
            thread_local! {
                static FILE: std::cell::RefCell<Option<std::fs::File>> = const { std::cell::RefCell::new(None) };
            }
            let chain = &self.resources.as_ref().unwrap().swap_chain;
            let mut stats = windows::Win32::Graphics::Dxgi::DXGI_FRAME_STATISTICS::default();
            let mut qpc = 0;
            unsafe { QueryPerformanceCounter(&mut qpc); }
            let id = unsafe { chain.GetLastPresentCount() }.unwrap_or_default();
            let status = unsafe { chain.GetFrameStatistics(&mut stats) }.err().map_or(0, |e| e.code().0);
            FILE.with_borrow_mut(|file| {
                let out = file.get_or_insert_with(|| {
                    let mut f = std::fs::File::create(std::path::PathBuf::from(dir).join("dxgi.csv")).unwrap();
                    writeln!(f,"qpc,submitted,presented,refresh,sync_refresh,sync_qpc,status,present_status").unwrap();
                    f
                });
                writeln!(out,"{qpc},{id},{},{},{},{},{status},{}",stats.PresentCount,stats.PresentRefreshCount,stats.SyncRefreshCount,stats.SyncQPCTime,result.0).unwrap();
            });
        }
        """
source.write_text(text.replace(anchor, probe + anchor), encoding="utf8")
check = "--check" in sys.argv
command = ["check"] if check else ["build", "--release"]
subprocess.run(["cargo", *command, "--offline", "--features", "visual-tests",
                "--target-dir", str(target), "--bin", "rustbar-dxgi", "-j", "3"], cwd=work, check=True)
if not check:
    shutil.copyfile(target / "release/rustbar-dxgi.exe", target / "rustbar-dxgi.exe")

