$ErrorActionPreference='Stop'
if(Get-Process rustbar -ErrorAction SilentlyContinue){throw 'Existing RustBar session'}
$meta = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
$version = ($meta.packages | Where-Object name -eq 'rustbar').version
$root = Join-Path $meta.target_directory "RustBar-$version-windows-x64"
$revision=((Get-Content "$root/examples/catalog.json" -Raw|ConvertFrom-Json).payload|ConvertFrom-Json).revision
$originalProfile=$env:LOCALAPPDATA
if($env:RUSTBAR_STORE){throw 'Use the official store for this test'}
try {
$env:LOCALAPPDATA="$env:TEMP\RustBar-Store-$([guid]::NewGuid().ToString('N'))"
$dir=New-Item -ItemType Directory -Force "$env:LOCALAPPDATA\RustBar\plugins"
$settings="$env:LOCALAPPDATA\RustBar\settings.json"
Copy-Item "$root/examples/plugins/load-meter.wasm" "$dir/headroom.wasm"
Copy-Item "$root/examples/plugins/rustbar-memory.json" "$dir/rustbar-cpu.json"
Copy-Item "$root/examples/plugins/rustbar-agents.json" "$dir/rustbar-power.json"
$hash=(Get-FileHash "$dir/headroom.wasm").Hash.ToLowerInvariant()
$rh=(Get-FileHash "$dir/rustbar-cpu.json").Hash.ToLowerInvariant()
$local=(Get-FileHash "$dir/rustbar-power.json").Hash
@{automatic_updates=$true;language=1;store_receipts=@{'headroom.wasm'=$hash;'rustbar-cpu.json'=$rh;'rustbar-power.json'=$rh};wasm_grants=@{'plugin/wasm:headroom'=$hash}}|ConvertTo-Json|Set-Content -Encoding utf8 $settings
$p=Start-Process "$root/rustbar.exe" -WindowStyle Hidden -ArgumentList '--standalone','--no-downloads','--no-audio','--plugins' -PassThru -RedirectStandardError signed-smoke.log
try{
for($i=0;$i -lt 35;$i++){Start-Sleep -Seconds 1;$new=Get-Content $settings -Raw|ConvertFrom-Json;if($new.catalog_revision -gt 0){break}}
if($new.catalog_revision -ne $revision){throw 'Signed revision missing'}
foreach($file in 'headroom.wasm','rustbar-cpu.json'){
if((Get-FileHash "$dir/$file").Hash -ne (Get-FileHash "$root/examples/plugins/$file").Hash){throw 'Download did not match'}
if($new.store_receipts.$file -ne (Get-FileHash "$dir/$file").Hash){throw 'Receipt mismatch'}
}
if((Get-FileHash "$dir/rustbar-power.json").Hash -ne $local){throw 'Local edit was overwritten'}
if($new.versions.'headroom.wasm'[0] -ne $hash -or $new.versions.'rustbar-cpu.json'[0] -ne $rh){throw 'Version history mismatch'}
if((Get-FileHash "$dir/.versions/headroom.wasm/$hash").Hash -ne $hash -or (Get-FileHash "$dir/.versions/rustbar-cpu.json/$rh").Hash -ne $rh){throw 'Backup mismatch'}
if($new.wasm_grants.'plugin/wasm:headroom' -or 'plugin/wasm:headroom' -notin $new.disabled_plugins){throw 'Changed code still approved'}
"Signed automatic update passed: two replacements, one local modification preserved, WebAssembly approval revoked"
}finally{if(!$p.HasExited){[void]$p.CloseMainWindow();$p.WaitForExit(5000)};Get-Content signed-smoke.log -Tail 4}
} finally { $env:LOCALAPPDATA=$originalProfile }
