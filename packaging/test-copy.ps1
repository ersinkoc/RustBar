# Creates an isolated Shell copy job and checks both Windows progress and destination hashes.
$ErrorActionPreference='Stop'
$root=Join-Path ([IO.Path]::GetTempPath()) "RustBar-Copy-$([guid]::NewGuid().ToString('N'))"
$src=Join-Path $root 'Source'
$dest=Join-Path $root 'Destination'
$test=cargo test --locked --release --no-run --message-format=json | ForEach-Object { $_ | ConvertFrom-Json } | Where-Object { $_.executable -and $_.target.name -eq 'rustbar' } | Select-Object -Last 1
if (!$test.executable) {throw 'Test binary unavailable'}
[void](New-Item -ItemType Directory -Path $src,$dest)
$sample=[byte[]]::new(32768)
[Random]::new(42).NextBytes($sample)
$count=4096
foreach($i in 1..$count){[IO.File]::WriteAllBytes((Join-Path $src "$i.bin"),$sample)}
$shell=New-Object -ComObject Shell.Application
$folder=$shell.NameSpace($dest)
$source=$shell.NameSpace($src)
if (!$folder -or !$source) {throw 'Shell folders unavailable'}
$env:RUSTBAR_COPY_PID="$PID"
$p=Start-Process -FilePath $test.executable -ArgumentList 'signals::explorer_copy','--ignored','--exact','--nocapture' -WindowStyle Hidden -PassThru -RedirectStandardOutput 'copy-probe.log' -RedirectStandardError 'copy-samples.log'
Remove-Item Env:\RUSTBAR_COPY_PID
Start-Sleep -Milliseconds 400
$folder.CopyHere($source.Items(),0)
$timeout=[datetime]::UtcNow.AddSeconds(90)
do {
    Start-Sleep -Milliseconds 350
    $complete=([IO.Directory]::GetFiles($dest)).Count
} while ($complete -lt $count -and [datetime]::UtcNow -lt $timeout)
if (!$p.WaitForExit(45000)){throw 'Progress check timed out'}
Get-Content copy-samples.log,copy-probe.log
if ($complete -ne $count) {throw "Incomplete copy in $root"}
$hash=(Get-FileHash -LiteralPath (Join-Path $src '1.bin')).Hash
foreach ($file in [IO.Directory]::GetFiles($dest)){
    if ([Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([IO.File]::ReadAllBytes($file))) -ne $hash){throw 'Copy mismatch'}
}
Write-Output "Validated $count files, $($count * $sample.Length) bytes"
if ((Resolve-Path -LiteralPath $root).Path -ne $root -or (Split-Path $root -Leaf) -notmatch '^RustBar-Copy-[a-f0-9]{32}$') {throw 'Unexpected temporary root'}
Remove-Item -LiteralPath $root -Recurse -Force
if ($p.ExitCode -ne 0){throw 'Shell files copied but no progressing percentage was observed'}
