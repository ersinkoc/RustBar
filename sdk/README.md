# RustBar widget SDK

Build an import-free Rust WebAssembly widget using the included library and starter. The SDK needs Rust 2024 edition support and PowerShell 7. The starter and SDK have no external Rust dependencies.

## First run

From the extracted RustBar folder, drag `sdk/pulse.wasm` onto **Plugins**. Review the file and permissions, then choose **Allow and run**. Find **System pulse** in **Installed**. The meter shows the higher of CPU and memory utilization.

## Create a project

Run these commands from the extracted folder. Use a new lowercase name with letters, digits and underscores.

```powershell
rustup target add wasm32-unknown-unknown
.\sdk\new.ps1 -Name my_meter
.\my_meter\build.ps1 -HostPath "$PWD\rustbar.exe"
```

Edit `my_meter/starter/src/lib.rs`. The output is `my_meter/target/wasm32-unknown-unknown/release/my_meter.wasm`. The build script runs the workspace tests, builds the module and checks it with RustBar. It does not install or activate it. To rebuild the original starter, use `./sdk/build.ps1`.

## API

```rust
#![cfg_attr(target_arch = "wasm32", no_std)]
use core::fmt::{self, Write};
use rustbar_sdk::{Buffer, Metrics, Widget};

pub fn pulse(metrics: Metrics, out: &mut Buffer) -> fmt::Result {
    let free = 100 - metrics.memory;
    let mut value = Buffer::new();
    write!(value, "{free}%")?;
    Widget::new("Memory reserve", value.text())
        .detail("Available memory")
        .progress(free)
        .encode(out)
}
rustbar_sdk::widget!(pulse);
```

Replace the starter test as well when changing its output. The host supplies Unix seconds, optional CPU utilization and memory utilization. Percentages range from 0 to 100. Use `.series(&[10, 20, 40])` for up to 60 chart samples. The encoder checks title, value and detail byte limits of 96, 128 and 320 and escapes JSON strings into a fixed 4 KiB buffer.

The macro exports `render(i64, i32, i32) -> i32` and `rustbar_output() -> i32`. The first returns the encoded byte length and the second returns its linear memory offset. Older zero-offset modules remain compatible. Each refresh creates a new single-threaded instance with 2 MiB maximum linear memory and 200,000 fuel. There are no host imports, persistent guest state or external actions. Use the bundled RustBar build that supports the output pointer export.

## Validate a file

```powershell
$p = Start-Process .\rustbar.exe -ArgumentList '--check-widget','sdk\pulse.wasm' -PassThru -Wait -WindowStyle Hidden
$p.ExitCode
```

Exit code 0 means the host accepted the JSON document or successfully ran the WebAssembly widget under four synthetic input pairs. Exit code 2 means invalid input or a rejected module. Validation runs guest code in the interpreter without changing the plugin directory or approval settings. Check the source before installation.

## Daily collection recipes

Choose a recipe when generating a project. Omitting `-Recipe` keeps the original
pulse starter. Each recipe has a native unit test and compiles to an import-free
module with the same output ABI.

```powershell
./sdk/new.ps1 -Name my_day -Recipe day_arc
./my_day/build.ps1 -HostPath "$PWD/rustbar.exe"
./sdk/check-recipes.ps1 -HostPath "$PWD/rustbar.exe"
```

| Recipe | Input used | Output |
| --- | --- | --- |
| [day_arc](recipes/day_arc.rs) | Unix seconds | UTC time and elapsed day |
| [week_path](recipes/week_path.rs) | Unix seconds | Monday-based UTC weekday and week progress |
| [load_gap](recipes/load_gap.rs) | CPU and memory | Absolute difference in percentage points or a waiting state |

The host supplies all three metrics to every module. The tests use synthetic
values. The check script creates temporary projects next to the SDK and runs
each through the host without installing anything. Use a writable extract.
