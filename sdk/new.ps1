# Copy a self-contained Rust widget project to a new directory.
param([Parameter(Mandatory)][ValidatePattern('^[a-z][a-z0-9_]{0,47}$')][string]$Name,[ValidateSet('pulse','day_arc','week_path','load_gap')][string]$Recipe='pulse')
$ErrorActionPreference='Stop'
if ($Name -cnotmatch '^[a-z][a-z0-9_]{0,47}$'){throw 'Use a lowercase Rust package name'}
$destination=Join-Path $PWD $Name
if (Test-Path -LiteralPath $destination){throw 'Destination exists'}
[void](New-Item -ItemType Directory -Path $destination)
foreach ($file in 'Cargo.toml','Cargo.lock','src/lib.rs','starter/Cargo.toml','starter/src/lib.rs','build.ps1','README.md'){
    $dest=Join-Path $destination $file
    [void](New-Item -ItemType Directory -Force (Split-Path $dest -Parent))
    $source=Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot $file)
    if ($file -eq 'starter/src/lib.rs' -and $Recipe -ne 'pulse') {
        $source=Get-Content -Raw -LiteralPath (Join-Path $PSScriptRoot "recipes/$Recipe.rs")
    }
    if ($file -eq 'build.ps1'){
        $source=$source.Replace('-p pulse',"-p $Name").Replace('/pulse.wasm',"/$Name.wasm")
    } elseif ($file -in 'starter/Cargo.toml','Cargo.lock'){
        $source=$source.Replace('name = "pulse"',('name = "'+$Name+'"'))
    }
    [IO.File]::WriteAllText($dest,$source,[Text.UTF8Encoding]::new($false))
}
Write-Output "Edit $destination/starter/src/lib.rs and run build.ps1 -HostPath <path to rustbar.exe>"
