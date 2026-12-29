$ErrorActionPreference = 'Stop'
$id = "RustBar.LocalTest.$([Guid]::NewGuid().ToString('N'))"
$entry = "HKCU:\Software\Classes\AppUserModelId\$id"
if(Test-Path -LiteralPath $entry){throw "Unexpected registration collision"}
New-Item -Path $entry -ErrorAction Stop | Out-Null
try{
    New-ItemProperty -LiteralPath $entry -Name DisplayName -Value 'RustBar local test' -PropertyType String | Out-Null
    $env:RUSTBAR_TOAST_FIXTURE=$id
    cargo test --release --locked surfaces::tests::native_toast -- --ignored --nocapture
    if($LASTEXITCODE){throw 'Native test toast did not confirm delivery'}
}finally{
    Remove-Item Env:\RUSTBAR_TOAST_FIXTURE -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $entry -ErrorAction Stop
}
