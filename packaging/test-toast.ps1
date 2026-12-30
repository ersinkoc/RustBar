param([switch]$KeepCenterOpen)
$ErrorActionPreference = 'Stop'
$id = "RustBar.LocalTest.$([Guid]::NewGuid().ToString('N'))"
$entry = "HKCU:\Software\Classes\AppUserModelId\$id"
if(Test-Path -LiteralPath $entry){throw "Unexpected registration collision"}
New-Item -Path $entry -ErrorAction Stop | Out-Null
try{
    New-ItemProperty -LiteralPath $entry -Name DisplayName -Value 'RustBar local test' -PropertyType String | Out-Null
    $env:RUSTBAR_TOAST_FIXTURE=$id
    $test = if ($KeepCenterOpen) { 'surfaces::tests::open_center_reply' } else { 'surfaces::tests::native_toast' }
    cargo test --release --locked $test -- --exact --ignored --nocapture
    if($LASTEXITCODE){throw 'Native test toast did not confirm delivery'}
}finally{
    Remove-Item Env:\RUSTBAR_TOAST_FIXTURE -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $entry -ErrorAction Stop
}
