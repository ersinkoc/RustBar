# Run from a checkout or from the extracted portable distribution.
param([string]$HostPath)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
if (!$HostPath) {
    $HostPath=Join-Path $root 'rustbar.exe'
    if (!(Test-Path -LiteralPath $HostPath)) {$HostPath=Join-Path $root 'target/release/rustbar.exe'}
}
if (!(Test-Path -LiteralPath $HostPath -PathType Leaf)){throw 'Build RustBar first or pass -HostPath'}
$target=Join-Path $PSScriptRoot 'target'
$manifest=Join-Path $PSScriptRoot 'Cargo.toml'
cargo test --manifest-path $manifest --target-dir $target --workspace --locked
if ($LASTEXITCODE){throw 'SDK tests failed'}
cargo build --manifest-path $manifest --target-dir $target --locked --release --target wasm32-unknown-unknown -p pulse
if ($LASTEXITCODE){throw 'Build failed. Check rustup target add wasm32-unknown-unknown'}
$file=Join-Path $target 'wasm32-unknown-unknown/release/pulse.wasm'
$p=Start-Process -FilePath $HostPath -WindowStyle Hidden -ArgumentList @('--check-widget',('"{0}"' -f $file)) -Wait -PassThru
if ($p.ExitCode -ne 0){throw "RustBar rejected the module (exit $($p.ExitCode))"}
Write-Output "Validated with the RustBar host: $file"
Get-FileHash -LiteralPath $file | Format-List Hash
