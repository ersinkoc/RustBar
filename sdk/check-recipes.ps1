# Build in new disposable directories. Never overwrite installed widgets.
param([Parameter(Mandatory)][string]$HostPath,[string]$Output)
$ErrorActionPreference='Stop'
$hostFile=(Resolve-Path -LiteralPath $HostPath).Path
$work=Join-Path $PSScriptRoot ('rustbar-recipes-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $work|Out-Null
if($Output){New-Item -ItemType Directory -Force -Path $Output|Out-Null;$Output=(Resolve-Path -LiteralPath $Output).Path}
Push-Location $work
try {
    foreach ($name in 'day_arc','week_path','load_gap'){
        & "$PSScriptRoot/new.ps1" -Name $name -Recipe $name
        & "./$name/build.ps1" -HostPath $hostFile
        if($Output){Copy-Item "$name/target/wasm32-unknown-unknown/release/$name.wasm" $Output}
    }
} finally {
    Pop-Location
    $resolved=(Resolve-Path -LiteralPath $work).Path
    if($resolved -eq $work -and (Split-Path $resolved -Leaf) -match '^rustbar-recipes-[a-f0-9]{32}$'){
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
