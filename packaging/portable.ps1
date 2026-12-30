$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
Push-Location $root
try {
    cargo build --release --locked -j 1 --bin rustbar --example direct_client --example handoff
    if ($LASTEXITCODE) {throw 'Release build failed'}
    $meta = cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json
    $version = ($meta.packages | Where-Object name -eq 'rustbar').version
    $dir = Join-Path $meta.target_directory "RustBar-$version-windows-x64"
    $zip = "$dir.zip"
    New-Item -ItemType Directory -Force $dir | Out-Null
    $files = @('rustbar.exe','README.md','PLUGINS.md','TRAY.md','client/registration.rs','examples/handoff.rs','examples/handoff.exe','examples/direct_client.rs','examples/direct_client.exe','examples/system-drive.ps1','examples/services/github-status.json','examples/services/rust.json')
    Add-Type -AssemblyName System.IO.Compression.FileSystem
    $files += @(Get-ChildItem -LiteralPath 'examples/plugins' -File -Filter '*.json' | ForEach-Object { "examples/plugins/$($_.Name)" })
    $temp = Join-Path $meta.target_directory "portable-$([guid]::NewGuid().ToString('N')).zip"
    $archive = [IO.Compression.ZipFile]::Open($temp, [IO.Compression.ZipArchiveMode]::Create)
    try{
        foreach ($file in $files) {
            $source = if ($file -in @('rustbar.exe','examples/direct_client.exe','examples/handoff.exe')) { Join-Path $meta.target_directory "release\$file" } else { Join-Path $root $file }
            $destination = Join-Path $dir $file
            New-Item -ItemType Directory -Force (Split-Path $destination -Parent) | Out-Null
            Copy-Item -LiteralPath $source -Destination $destination -Force
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $source, $file)
        }
    } finally { $archive.Dispose() }
    $archive = [IO.Compression.ZipFile]::OpenRead($temp)
    try {
        $stream = $archive.GetEntry('rustbar.exe').Open()
        try {
            $hash = (Get-FileHash -InputStream $stream).Hash
            if ($hash -ne (Get-FileHash "$dir\rustbar.exe").Hash){throw 'Executable hash mismatch'}
        } finally { $stream.Dispose() }
        if ($archive.Entries.Count -ne $files.Count){throw 'Incomplete archive'}
    } finally { $archive.Dispose() }
    Move-Item -LiteralPath $temp -Destination $zip -Force
    Get-FileHash $zip | Format-List
} finally { Pop-Location }
