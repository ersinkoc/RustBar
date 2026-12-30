# Run outside the unattended suite. Opens and closes only its own application instance.
param([string]$HostPath='target/release/rustbar.exe')
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$previous=$env:LOCALAPPDATA
Push-Location $root
try {
    # The private runner already verified a separate desktop and uses a fresh profile.
    if ($env:RUSTBAR_PRIVATE_BENCH -ne '1' -and (Get-Process rustbar -ErrorAction SilentlyContinue)){
        throw 'Close the existing RustBar instance first or use the private desktop runner'
    }
    $env:LOCALAPPDATA=Join-Path $env:TEMP ("RustBar-Recovery-"+[guid]::NewGuid().ToString('N'))
    $profileDir=Join-Path $env:LOCALAPPDATA 'RustBar'
    $plugins=Join-Path $profileDir 'plugins'
    $archive=Join-Path $plugins '.versions/headroom.wasm'
    New-Item -ItemType Directory -Force $archive|Out-Null
    $old=(Get-FileHash examples/plugins/load-meter.wasm).Hash.ToLowerInvariant()
    $new=(Get-FileHash examples/plugins/headroom.wasm).Hash.ToLowerInvariant()
    Copy-Item examples/plugins/load-meter.wasm "$archive/$old"
    Copy-Item examples/plugins/headroom.wasm "$plugins/headroom.wasm"
    @{old=$old;new=$new;rollback=$true}|ConvertTo-Json|Set-Content "$archive/pending.json" -Encoding utf8NoBOM
    $settings=Join-Path $profileDir 'settings.json'
    @{language=0;tasks=@('Recovery fixture');store_receipts=@{'headroom.wasm'=$old};wasm_grants=@{'plugin/wasm:headroom'=$old}} |
        ConvertTo-Json -Depth 6|Set-Content "$profileDir/settings.good.json" -Encoding utf8NoBOM
    '{"tasks":["unfinished'|Set-Content $settings -Encoding utf8NoBOM
    $broken=(Get-FileHash $settings).Hash
    foreach($pass in 1,2){
        $child=Start-Process $HostPath -WindowStyle Hidden -ArgumentList '--standalone','--no-downloads','--no-audio','--versions' -PassThru -RedirectStandardError "$profileDir/run-$pass.log"
        try{
            for ($n=0;$n -lt 100;$n++){
                Start-Sleep -Milliseconds 100
                $child.Refresh()
                if($child.HasExited){throw "Early exit. See $profileDir/run-$pass.log"}
                if($child.MainWindowHandle -ne 0){break}
            }
            if($child.MainWindowHandle -eq 0){throw 'Missing main window'}
            $prefs=Get-Content $settings -Raw|ConvertFrom-Json
            $copies=@(Get-ChildItem $profileDir -Filter 'settings.damaged-*')
            if($copies.Count -ne 1 -or (Get-FileHash $copies[0].FullName).Hash -ne $broken){throw 'Diagnostic copy mismatch'}
            if($prefs.language -ne 0 -or $prefs.tasks[0] -ne 'Recovery fixture'){throw 'Preferences lost'}
            if($prefs.store_receipts.'headroom.wasm' -ne $new -or (Test-Path "$archive/pending.json")){throw 'Uncommitted receipt'}
            if($prefs.versions.'headroom.wasm'.Count -ne 1 -or $prefs.versions.'headroom.wasm'[0] -ne $old){throw 'Unexpected history'}
            if($prefs.wasm_grants.'plugin/wasm:headroom' -or 'plugin/wasm:headroom' -notin $prefs.disabled_plugins -or 'headroom.wasm' -notin $prefs.held_widgets){throw 'Invalid rollback state'}
            Write-Output "Recovery pass $pass succeeded"
        }finally{
            if(!$child.HasExited){[void]$child.CloseMainWindow();if(!$child.WaitForExit(6000)){throw 'Failed to close test window'}}
        }
    }
}finally{
    $env:LOCALAPPDATA=$previous
    Pop-Location
}
