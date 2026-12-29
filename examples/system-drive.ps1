param([switch]$Watch)
$ErrorActionPreference = 'Stop'
$folder = Join-Path $env:LOCALAPPDATA 'RustBar\plugins'
New-Item -ItemType Directory -Force -Path $folder | Out-Null
$path = Join-Path $folder 'system-drive.json'
do {
    $drive = [System.IO.DriveInfo]::new($env:SystemDrive)
    $free = $drive.AvailableFreeSpace
    $data = [ordered]@{
        version = 1
        title = "Storage  /  $($drive.Name)"
        value = ('{0:N1} GiB free' -f ($free / 1GB))
        detail = ('{0:N1} GiB total' -f ($drive.TotalSize / 1GB))
        progress = [int](100 * (1 - $free / $drive.TotalSize))
        action = 'overview'
    }
    $temp = Join-Path $folder "system-drive-$PID.tmp"
    [System.IO.File]::WriteAllText($temp, ($data | ConvertTo-Json))
    Move-Item -LiteralPath $temp -Destination $path -Force
    if ($Watch) { Start-Sleep -Seconds 10 }
} while ($Watch)
