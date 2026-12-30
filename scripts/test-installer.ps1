# Run against the staged ZIP in a disposable profile. No network or user shortcuts.
param([string]$PreviousPackage)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$version=& "$PSScriptRoot/version.ps1"
$package=Join-Path $root "target/RustBar-$version-windows-x64.zip"
$installer=Join-Path $root 'install.ps1'
$sandbox=Join-Path ([IO.Path]::GetTempPath()) ("RustBar-Setup-"+[guid]::NewGuid().ToString('N'))
$profileBefore=$env:LOCALAPPDATA
try {
    $env:LOCALAPPDATA=$sandbox
    $app=Join-Path $sandbox 'Programs\RustBar'
    $exe=Join-Path $app 'rustbar.exe'
    $settings=Join-Path $sandbox 'RustBar\settings.json'
    [void][IO.Directory]::CreateDirectory((Split-Path $settings -Parent))
    [IO.File]::WriteAllText($settings,'{"language":0,"motion":false}')
    $original=(Get-FileHash $settings).Hash
    if($PreviousPackage){& $installer -PackagePath $PreviousPackage -NoShortcut}
    & $installer -PackagePath $package -NoShortcut
    $expected=(Get-FileHash $exe).Hash
    if((& $exe --version | Out-String).Trim() -cne "RustBar $version"){throw 'Wrong installed version'}
    $stamp=(Get-Item $exe).LastWriteTimeUtc
    & $installer -PackagePath $package -NoShortcut
    if((Get-Item $exe).LastWriteTimeUtc -ne $stamp){throw 'Redundant update'}
    $bad=Join-Path $sandbox (Split-Path $package -Leaf)
    [IO.File]::WriteAllText($bad,'incomplete')
    Copy-Item -LiteralPath "$package.sha256" -Destination "$bad.sha256"
    try {
        & $installer -PackagePath $bad -Repair -NoShortcut
        throw 'Corrupt payload accepted'
    } catch { if($_.Exception.Message -notlike 'SHA-256 mismatch*'){throw} }
    if((Get-FileHash $exe).Hash -ne $expected){throw 'Invalid download altered the installation'}
    [IO.File]::WriteAllText($exe,'broken')
    & $installer -PackagePath $package -Repair -NoShortcut
    if((Get-FileHash $exe).Hash -ne $expected){throw 'Repair failed'}
    $extra=Join-Path $app 'keep.txt'
    [IO.File]::WriteAllText($extra,'user file')
    & $installer -Uninstall -NoShortcut
    if((Test-Path $exe) -or !(Test-Path $extra) -or (Get-FileHash $settings).Hash -ne $original){throw 'Uninstall changed user files'}
    [IO.File]::WriteAllText($exe,'not managed')
    try {
        & $installer -PackagePath $package -NoShortcut
        throw 'Unmanaged file replaced'
    } catch { if($_.Exception.Message -notlike 'An unmanaged executable*'){throw} }
    if([IO.File]::ReadAllText($exe) -ne 'not managed'){throw 'Unmanaged executable changed'}
    'Installer checks passed'
} finally {
    $env:LOCALAPPDATA=$profileBefore
    if([IO.Directory]::Exists($sandbox) -and [IO.Path]::GetFileName($sandbox) -match '^RustBar-Setup-[a-f0-9]{32}$' -and
       [IO.Path]::GetDirectoryName($sandbox) -eq [IO.Path]::GetTempPath().TrimEnd('\')){
        [IO.Directory]::Delete($sandbox,$true)
    }
}
