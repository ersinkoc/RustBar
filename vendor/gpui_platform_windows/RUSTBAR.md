# Windows compositor clock

Source [gpui_platform_windows 0.3.0](https://crates.io/crates/gpui_platform_windows/0.3.0), published by the GPUI project under the [Apache 2.0 license](LICENSE-APACHE).

RustBar modifies only `src/vsync.rs`. The Windows 11 backend waits for the compositor clock, retries one short wake and falls back to DWM when the clock is unavailable. The signal thread uses above-normal priority. The fallback handles both performance-counter frequencies and display refresh fractions.

The Cargo patch is local to this checkout. Cargo's registry cache stays unchanged. See [measurements](../../docs/CLOCK.md).
