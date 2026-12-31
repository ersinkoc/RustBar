# Verify the real on-demand Island meter without acquiring any screen content.
$ErrorActionPreference='Stop'
if($env:RUSTBAR_PRIVATE_BENCH -ne '1'){throw 'Use scripts/measure-isolated.py --mode meter'}
$root=Split-Path $PSScriptRoot -Parent
$binary=Join-Path $root 'target/rustbar-visual.exe'
foreach($clock in 'adaptive','queue','event'){
    $env:LOCALAPPDATA=Join-Path $env:TEMP ('RustBar-Meter-'+[guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Force "$env:LOCALAPPDATA/RustBar"|Out-Null
    @{language=0;motion=$true;island_popups=$false}|ConvertTo-Json|Set-Content "$env:LOCALAPPDATA/RustBar/settings.json"
    $log=Join-Path $env:LOCALAPPDATA 'meter.log'
    $options=@('--standalone','--no-downloads','--no-audio','--bottom','--show-dock','--frame-timing','--bench-meter')
    if($clock -eq 'queue'){$options+='--queue-clock'}
    if($clock -eq 'event'){$options+='--event-clock'}
    $child=Start-Process $binary -ArgumentList $options -PassThru -WindowStyle Hidden -RedirectStandardError $log
    try {
        if(!$child.WaitForExit(35000) -or $child.ExitCode -or !(Select-String 'Completed meter stopped sampling' $log -Quiet)){
            Get-Content $log -Tail 10
            throw "Failed to verify $clock clock"
        }
        "$clock clock"
        Get-Content $log|Select-String 'Meter intervals|Completed meter'|ForEach-Object {$_.Line}
    } finally {
        if(!$child.HasExited){
            [void]$child.CloseMainWindow()
            if(!$child.WaitForExit(5000)){$child.Kill()}
        }
    }
}
