# Run against the exact release binary after the signing step.
$ErrorActionPreference='Stop'
function Test-ReleasePair([string]$Manifest,[string]$File,[int]$Expected) {
    $child=Start-Process -FilePath target/release/rustbar.exe -WindowStyle Hidden -ArgumentList '--verify-update',$Manifest,$File -Wait -PassThru
    if($child.ExitCode -ne $Expected){throw "Unexpected verification result $($child.ExitCode)"}
}
$meta='target/RustBar-update.json'
$binary='target/release/rustbar.exe'
$bad="target/invalid-$([guid]::NewGuid().ToString('N')).json"
try {
    Test-ReleasePair $meta $binary 0
    Test-ReleasePair $meta $meta 2
    $data=Get-Content $meta -Raw|ConvertFrom-Json
    $data.payload+=' '
    $data|ConvertTo-Json -Compress|Set-Content $bad -Encoding utf8NoBOM
    Test-ReleasePair $bad $binary 2
    'Verified release pair and rejected changed metadata and mismatched content.'
} finally {
    if(Test-Path $bad){Remove-Item -LiteralPath $bad}
}
