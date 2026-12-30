param([switch]$Preview)
$ErrorActionPreference = 'Stop'
$id = "RustBar.LocalTest.$([Guid]::NewGuid().ToString('N'))"
$entry = "HKCU:\Software\Classes\AppUserModelId\$id"
if(Test-Path -LiteralPath $entry){throw "Unexpected registration collision"}
New-Item -Path $entry -ErrorAction Stop | Out-Null
try{
    New-ItemProperty -LiteralPath $entry -Name DisplayName -Value 'RustBar Studio' -PropertyType String | Out-Null
    $env:RUSTBAR_TOAST_FIXTURE=$id
    if ($Preview) {
        $p = Start-Process target\rustbar-visual.exe -WindowStyle Hidden -ArgumentList '--standalone','--no-audio','--no-downloads','--activity','--visual-test','--native-center' -PassThru -RedirectStandardError 'native-center.log'
        if (!$p.WaitForExit(45000) -or $p.ExitCode -ne 0) {throw 'Visual notification test failed'}
        Get-Content native-center.log
        if (!(Select-String -Quiet -Path native-center.log -Pattern 'Windows toast check passed')) {throw 'No notification confirmation'}
    } else {
        cargo test --release --locked integrations::real_notification_center -- --exact --ignored --nocapture
        if ($LASTEXITCODE) {throw 'Windows notification test failed'}
    }
}finally{
    Remove-Item Env:\RUSTBAR_TOAST_FIXTURE -ErrorAction SilentlyContinue
    Remove-Item -LiteralPath $entry -ErrorAction Stop
}
