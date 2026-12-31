# Windows end-to-end import checks using synthetic data and a private profile.
param([string]$Binary='target/release/rustbar.exe')
$ErrorActionPreference='Stop'
$original=$env:LOCALAPPDATA
$root=Join-Path ([IO.Path]::GetTempPath()) ('RustBar-Quota-'+[guid]::NewGuid().ToString('N'))
$env:LOCALAPPDATA=$root
try {
    $reset=[DateTimeOffset]::UtcNow.AddHours(3)
    $v=@{workspace='private';rate_limits=@{five_hour=@{used_percentage=82;resets_at=$reset.ToUnixTimeSeconds()};seven_day=@{used_percentage=31;resets_at=$reset.AddDays(3).ToUnixTimeSeconds()}}}
    $v|ConvertTo-Json -Compress -Depth 5|pwsh -NoProfile -File "$PSScriptRoot/quota.ps1" -Claude -Binary $Binary
    if($LASTEXITCODE){throw 'Claude import failed'}
    $path=Join-Path $root 'RustBar/quotas/Claude.json'
    $raw=Get-Content $path -Raw
    $row=$raw|ConvertFrom-Json
    if($raw.Contains('private') -or $row.limits.Count -ne 2 -or $row.limits[0].used -ne 82){throw 'Claude metadata mismatch'}
    & "$PSScriptRoot/quota.ps1" -Model gemini-pro -RemainingPercent 58 -ResetsAt $reset -Binary $Binary
    $gemini=Get-Content "$root/RustBar/quotas/Gemini.json" -Raw|ConvertFrom-Json
    if([math]::Abs($gemini.limits[0].used-42) -gt 0.001 -or $gemini.limits[0].reset -ne $reset.ToUnixTimeSeconds()){throw 'Gemini metadata mismatch'}
    $v.rate_limits.five_hour.used_percentage=121
    $v|ConvertTo-Json -Compress -Depth 5|pwsh -NoProfile -File "$PSScriptRoot/quota.ps1" -Claude -Binary $Binary 2>$null
    if(!$LASTEXITCODE -or (Get-Content $path -Raw) -cne $raw){throw 'Invalid input replaced good data'}
    'Passed quota import, filtering, countdown timestamp and malformed input checks'
    $global:LASTEXITCODE=0
} finally {
    $env:LOCALAPPDATA=$original
    if((Split-Path $root -Leaf) -match '^RustBar-Quota-[a-f0-9]{32}$' -and (Test-Path -LiteralPath $root)){
        Remove-Item -LiteralPath $root -Recurse -Force
    }
}
