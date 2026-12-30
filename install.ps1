#Requires -Version 5.1
<#
.SYNOPSIS
Install or update RustBar for the current Windows user.
.DESCRIPTION
Uses the latest stable GitHub release. Only rustbar.exe is extracted.
Settings and plugins under LocalAppData\RustBar are never removed.
#>
[CmdletBinding(DefaultParameterSetName='Latest')]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\RustBar'),
    [Parameter(ParameterSetName='Local', Mandatory=$true)]
    [string]$PackagePath,
    [Parameter(ParameterSetName='Remove', Mandatory=$true)]
    [switch]$Uninstall,
    [Parameter(ParameterSetName='Latest')][Parameter(ParameterSetName='Local')]
    [switch]$Repair,
    [Parameter(ParameterSetName='Latest')][Parameter(ParameterSetName='Local')]
    [switch]$Launch,
    [switch]$NoShortcut
)

$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT' -or ![Environment]::Is64BitOperatingSystem) {
    throw 'RustBar requires Windows 11 with x64 application support.'
}
$root = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($InstallDir)
$exe = Join-Path $root 'rustbar.exe'
$receipt = Join-Path $root '.rustbar-install.json'
$repo = 'ersinkoc/RustBar'
$source = "https://github.com/$repo/releases/download"
$old = $null
if (Test-Path -LiteralPath $receipt) {
    $old = Get-Content -Raw -LiteralPath $receipt | ConvertFrom-Json
    if ($old.repository -cne $repo -or $old.version -notmatch '^\d+\.\d+\.\d+$' -or $old.sha256 -notmatch '^[a-f0-9]{64}$') {
        throw "Invalid installation receipt in $root. Choose another -InstallDir."
    }
} elseif (Test-Path -LiteralPath $exe) {
    throw "An unmanaged executable already exists at $exe. Choose another -InstallDir."
}

function Test-RustBarClosed {
    foreach ($process in Get-Process -Name rustbar -ErrorAction SilentlyContinue) {
        if ($process.Path -eq $exe) { throw 'Quit RustBar, then run this command again.' }
    }
}

function Set-RustBarShortcut([bool]$Remove) {
    if ($NoShortcut) { return }
    $folder = [Environment]::GetFolderPath('Programs')
    if (!$folder) { throw 'Start menu unavailable. Use -NoShortcut.' }
    $path = Join-Path $folder 'RustBar.lnk'
    $shell = New-Object -ComObject WScript.Shell
    $link = $shell.CreateShortcut($path)
    if ((Test-Path -LiteralPath $path) -and $link.TargetPath -ne $exe) {
        if (!$Remove) { Write-Warning 'Preserved a RustBar shortcut pointing elsewhere.' }
        return
    }
    if ($Remove) {
        if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
    } else {
        $link.TargetPath = $exe
        $link.Arguments = ''
        $link.WorkingDirectory = $root
        $link.IconLocation = "$exe,0"
        $link.Description = 'RustBar'
        $link.Save()
    }
}

if ($Uninstall) {
    if (!$old) { Write-Output 'RustBar is not installed here.'; return }
    Test-RustBarClosed
    if (Test-Path -LiteralPath $exe) {
        if ((Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -ne $old.sha256) {
            throw 'The installed executable changed. Inspect it before uninstalling.'
        }
        Remove-Item -LiteralPath $exe
    }
    Set-RustBarShortcut $true
    Remove-Item -LiteralPath $receipt
    if (!(Get-ChildItem -LiteralPath $root -Force)) { [IO.Directory]::Delete($root) }
    Write-Output 'RustBar removed. Settings and plugins were preserved.'
    return
}

$previousProtocol = [Net.ServicePointManager]::SecurityProtocol
$ProgressPreference = 'SilentlyContinue'
$stage = $null
try {
    [Net.ServicePointManager]::SecurityProtocol = $previousProtocol -bor [Net.SecurityProtocolType]::Tls12
    if ($PackagePath) {
        $zip = (Get-Item -LiteralPath $PackagePath).FullName
        if ([IO.Path]::GetFileName($zip) -cnotmatch '^RustBar-(\d+\.\d+\.\d+)-windows-x64\.zip$') {
            throw 'Expected RustBar-VERSION-windows-x64.zip and a matching .sha256 file.'
        }
        $version = $Matches[1]
    } else {
        $release = Invoke-RestMethod -Uri "https://api.github.com/repos/$repo/releases/latest" -Headers @{Accept='application/vnd.github+json';'Cache-Control'='no-cache'} -TimeoutSec 30
        if ($release.draft -or $release.prerelease -or $release.tag_name -cnotmatch '^v(\d+\.\d+\.\d+)$') {
            throw 'No stable RustBar release was found.'
        }
        $version = $Matches[1]
    }
    $name = "RustBar-$version-windows-x64.zip"
    if ($old -and [version]$old.version -gt [version]$version) { throw 'Refusing to downgrade RustBar.' }
    $current = $old -and !$Repair -and $old.version -eq $version -and
        (Test-Path -LiteralPath $exe -PathType Leaf) -and
        (Get-FileHash -LiteralPath $exe -Algorithm SHA256).Hash -eq $old.sha256
    if ($current) {
        Write-Output "RustBar $version is already up to date."
    } else {
        Test-RustBarClosed
        [void][IO.Directory]::CreateDirectory($root)
        $stage = Join-Path $root ('.stage-' + [guid]::NewGuid().ToString('N'))
        [void][IO.Directory]::CreateDirectory($stage)
        if (!$PackagePath) {
            $zip = Join-Path $stage $name
            foreach ($asset in "$name.sha256",$name) {
                if (@($release.assets | Where-Object name -CEQ $asset).Count -ne 1) {
                    throw "Release v$version is missing $asset."
                }
                Invoke-WebRequest -UseBasicParsing -Uri "$source/v$version/$asset" -OutFile (Join-Path $stage $asset) -TimeoutSec 300
            }
        }
        $checksum = [IO.File]::ReadAllText("$zip.sha256").Trim()
        $digest = (Get-FileHash -LiteralPath $zip -Algorithm SHA256).Hash.ToLowerInvariant()
        if ($checksum -cne "$digest  $name") { throw "SHA-256 mismatch for $name." }
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $candidate = Join-Path $stage 'rustbar.exe'
        $archive = [IO.Compression.ZipFile]::OpenRead($zip)
        try {
            $entries = @($archive.Entries | Where-Object FullName -CEQ 'rustbar.exe')
            if ($entries.Count -ne 1) { throw 'Missing or duplicate rustbar.exe in archive.' }
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entries[0], $candidate)
        } finally { $archive.Dispose() }
        $reported = (& $candidate --version | Out-String).Trim()
        if ($LASTEXITCODE -ne 0 -or $reported -cne "RustBar $version") { throw 'Executable version mismatch.' }
        $record = Join-Path $stage 'receipt.json'
        $hash = (Get-FileHash -LiteralPath $candidate -Algorithm SHA256).Hash
        [IO.File]::WriteAllText($record, (@{repository=$repo;version=$version;sha256=$hash} | ConvertTo-Json))
        $backup = Join-Path $stage 'previous.exe'
        if ($old -and [IO.File]::Exists($exe)) {
            [IO.File]::Replace($candidate, $exe, $backup)
        } else {
            [IO.File]::Move($candidate, $exe)
        }
        try {
            if ($old) { [IO.File]::Replace($record, $receipt, (Join-Path $stage 'previous.json')) }
            else { [IO.File]::Move($record, $receipt) }
        } catch {
            if ([IO.File]::Exists($backup)) {
                [IO.File]::Replace($backup, $exe, (Join-Path $stage 'failed.exe'))
            } else { [IO.File]::Delete($exe) }
            throw
        }
        Write-Output "Installed RustBar $version at $exe"
    }
} finally {
    [Net.ServicePointManager]::SecurityProtocol = $previousProtocol
    if ($stage -and [IO.Directory]::Exists($stage) -and
        [IO.Path]::GetDirectoryName($stage) -eq $root.TrimEnd('\') -and
        [IO.Path]::GetFileName($stage) -match '^\.stage-[a-f0-9]{32}$') {
        [IO.Directory]::Delete($stage, $true)
    }
}
Set-RustBarShortcut $false
if ($Launch) { Start-Process -FilePath $exe -WorkingDirectory $root }
