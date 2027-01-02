# Render sample data in fresh profiles. This command never requests notification access.
param([switch]$Reuse,[switch]$Materials,[switch]$Drop,[switch]$Dashboard,[switch]$Overview,[switch]$Launcher,[switch]$Player,[switch]$Island,[switch]$Updates,[switch]$Taskbar,[switch]$Worktrees,[switch]$Import,[switch]$Docker,[switch]$Store,[switch]$StoreBoards,[switch]$Actions,[switch]$Usage,[switch]$Shelf,[switch]$Feed,[switch]$Quotas,[switch]$Insights,[switch]$Designs,[switch]$Forms,[switch]$Desktop)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$previous=$env:LOCALAPPDATA
Push-Location $root
try {
    if (Get-Process rustbar-visual,rustbar-bench -ErrorAction SilentlyContinue) {throw 'Close the running dock first'}
    $binary=Join-Path $root 'target/rustbar-visual.exe'
    if (!$Reuse) {
        cargo build --locked --release --features visual-tests -j 2
        if ($LASTEXITCODE) {throw 'Visual build failed'}
        Copy-Item target/release/rustbar.exe $binary -Force
    }
    $catalog=((Get-Content examples/catalog.json -Raw|ConvertFrom-Json).payload|ConvertFrom-Json).files
    $dest=Join-Path $root 'target/previews'
    New-Item -ItemType Directory -Force $dest|Out-Null
    $checks=@{}
    $scenes=if($Materials){'materials','glass-clear'}elseif($Drop){'drop','drop-connected'}elseif($Desktop){'performance','markets','reminders','utilities','awake','world','zones','planner','bill-editor','pulse','screen-time','time-week','time-privacy','work-sets','quick-controls','schedule','recent','batteries','pull-grip','recent-dock'}elseif($Forms){'shape-0','shape-1','shape-2','shape-3','shape-4','form-0','form-1','form-2','form-3','form-4'}elseif($Designs){'snippets','colors','designs','designs-classic','designs-creator','bar-0','bar-1','bar-2','bar-3','bar-4','bar-5','bar-6','bar-7','bar-8','bar-9'}elseif($Insights){'insights','insights-offline'}elseif($Quotas){'island-quotas','quotas-stale','quotas-off'}elseif($Feed){'ticker','badges','feed-center','feed-bar'}elseif($Shelf){'shelf','shelf-image','update-badge'}elseif($Usage){'usage'}elseif($Actions){'actions'}elseif($StoreBoards){'catalog-sdk','catalog-data','catalog-wasm'}elseif($Store){'collection','collection-details','store-details','publisher-proof'}elseif($Docker){'docker'}elseif($Import){'import'}elseif($Worktrees){'worktrees'}elseif($Taskbar){'taskbar','compact'}elseif($Updates){'updates'}elseif($Island){'island'}elseif($Player){'media','halo','horizon'}elseif($Launcher){'commands','fallback'}elseif($Overview){'overview'}elseif($Dashboard){'home','layout-100','layout-150','layout-200'}else{'reentry','home','remove','denied','disabled','missing','unsupported','themes','versions','media','commands','wallpaper','strip','island'}
    foreach($scene in $scenes){
        $env:LOCALAPPDATA=Join-Path $env:TEMP ("RustBar-Preview-"+[guid]::NewGuid().ToString("N"))
        $plugins=Join-Path $env:LOCALAPPDATA 'RustBar/plugins'
        New-Item -ItemType Directory -Force $plugins|Out-Null
        Copy-Item examples/plugins/headroom.wasm $plugins
        $prefs=@{
            language=0
            spotlight='plugin/wasm:headroom'
            boards=@(@{name='Studio';cells=@('Time','plugin/wasm:headroom')},@{name='Focus';cells=@('plugin/wasm:headroom')})
            tasks=@('Review the new layout','Check notification filters','Publish local data')
            wasm_grants=@{'plugin/wasm:headroom'=$catalog.'headroom.wasm'}
            versions=@{'headroom.wasm'=@($catalog.'load-meter.wasm',$catalog.'peak-load.wasm')}
        }
        if($scene -like 'catalog-*'){
            $prefs.motion=$false
            $items=if($scene -eq 'catalog-data'){@('plugin/rustbar-cpu','plugin/rustbar-memory','plugin/rustbar-windows','plugin/rustbar-power','plugin/rustbar-agents','plugin/rustbar-downloads')}elseif($scene -eq 'catalog-sdk'){@('plugin/wasm:day_arc','plugin/wasm:week_path','plugin/wasm:load_gap')}else{@('plugin/wasm:load-meter','plugin/wasm:headroom','plugin/wasm:peak-load')}
            $prefs.boards=@(@{name='Widget samples';cells=@($items)})
            foreach($key in $items){
                $file=if($key.StartsWith('plugin/wasm:')){$key.Substring(12)+'.wasm'}else{$key.Substring(7)+'.json'}
                Copy-Item "examples/plugins/$file" $plugins -Force
                $copy=Join-Path $plugins $file
                if($file.EndsWith('.json')){[IO.File]::WriteAllText($copy,[IO.File]::ReadAllText($copy).Replace("`r`n","`n"),[Text.UTF8Encoding]::new($false))}
                if((Get-FileHash $copy).Hash -ne $catalog.$file){throw "Unexpected sample $file"}
                if($file.EndsWith('.wasm')){$prefs.wasm_grants[$key]=$catalog.$file}
            }
        }
        if($scene -eq 'horizon'){$prefs.horizon_player=$true}
        if($scene -eq 'halo'){$prefs.radial_player=$true}
        if ($scene -eq 'versions'){
            $hashes=@($catalog.'load-meter.wasm',$catalog.'peak-load.wasm',$catalog.'rustbar-power.json',$catalog.'rustbar-cpu.json',$catalog.'rustbar-memory.json')
            $prefs.store_receipts=@{'headroom.wasm'=$catalog.'headroom.wasm'}
            $prefs.versions=@{'headroom.wasm'=$hashes}
            $prefs.held_widgets=@('headroom.wasm')
            $prefs.disabled_plugins=@('plugin/wasm:headroom')
            $prefs.wasm_grants=@{}
            $prefs.archive_dates=@{}
            foreach($i in 0..4){$prefs.archive_dates["headroom.wasm/$($hashes[$i])"]="2026-12-$([int](29-$i))  14:15"}
        }
        if ($scene -eq 'wallpaper'){
            $prefs.motion=$false
            $prefs.material=2
            $prefs.wallpaper=(Resolve-Path assets/coast.png).Path
        }
        $prefs|ConvertTo-Json -Depth 6|Set-Content "$env:LOCALAPPDATA/RustBar/settings.json"
        $options=@('--standalone','--no-downloads','--no-audio')
        $mode=$scene
        if($mode -eq 'reentry'){$options+='--bench-reentry'}
        else {
            $options+='--visual-test'
            if($mode -eq 'remove'){$options+=@('--plugins','--remove-preview');$pic='gallery'}
            elseif($mode -eq 'versions'){$options+='--versions';$pic='gallery'}
            elseif($mode -eq 'themes'){$options+='--themes';$pic='gallery'}
            elseif($mode -in 'media','halo','horizon'){$options+=@('--media','--visual-media');$pic='media'}
            elseif($mode -eq 'commands'){$options+='--commands';$pic='commands'}
            elseif($mode -eq 'fallback'){$options+=@('--sample-windows','--desktops','--sample-shell-unavailable');$pic='windows'}
            elseif($mode -eq 'taskbar'){$options+=@('--taskbar','--panel','--sample-windows');$pic='taskbar'}
            elseif($mode -eq 'compact'){$options+=@('--taskbar','--sample-windows');$pic='taskbar'}
            elseif($mode -eq 'import'){$options+=@('--boards','--sample-import');$pic='import'}
            elseif($mode -like 'catalog-*'){$options+='--boards';$pic='widgets'}
            elseif($mode -in 'collection','collection-details'){$options+=@('--plugins','--sample-collection');if($mode -eq 'collection-details'){$options+='--sample-card'};$pic='gallery'}
            elseif($mode -eq 'publisher-proof'){$options+=@('--plugins','--sample-store','--sample-proof');$pic='gallery'}
            elseif($mode -eq 'store-details'){$options+=@('--plugins','--sample-store');$pic='gallery'}
            elseif($Materials){$options+='--materials';if($mode -eq 'glass-clear'){$options+=@('--clear-glass','--coast','--glass-enabled')};$pic='materials'}
            elseif($Drop){$options+=@('--drop','--sample-drop');if($mode -eq 'drop-connected'){$options+='--drop-connected'};$pic='drop'}
            elseif($Desktop){
                $options+='--sample-windows'
                $pic='dock'
                if($mode -eq 'performance'){$options+='--performance';$pic='performance'}
                if($mode -eq 'markets'){$options+=@('--boards','--sample-markets');$pic='widgets'}
                if($mode -eq 'reminders'){$options+=@('--boards','--sample-reminders');$pic='widgets'}
                if($mode -in 'utilities','awake'){$options+=@('--boards','--sample-utilities');if($mode -eq 'awake'){$options+='--sample-awake'};$pic='widgets'}
                if($mode -in 'world','zones'){$options+=@('--boards','--sample-world');if($mode -eq 'zones'){$options+='--sample-zone-list'};$pic='widgets'}
                if($mode -in 'planner','bill-editor'){$options+=@('--boards','--sample-planner');if($mode -eq 'bill-editor'){$options+='--sample-bill'};$pic='widgets'}
                if($mode -eq 'pulse'){$options+=@('--boards','--sample-pulse');$pic='widgets'}
                if($mode -eq 'recent'){$options+=@('--recent','--sample-recent');$pic='shelf'}
                if($mode -in 'screen-time','time-week','time-privacy'){$options+=@('--screen-time','--sample-time');if($mode -ne 'screen-time'){$options+="--$mode"};$pic='screen-time'}
                if($mode -eq 'work-sets'){$options+=@('--work-sets','--sample-sets');$pic='work-sets'}
                if($mode -eq 'quick-controls'){$options+=@('--quick-controls','--sample-controls');$pic='pocket'}
                if($mode -eq 'schedule'){$options+=@('--schedule','--sample-schedule')}
                if($mode -eq 'batteries'){$options+=@('--batteries','--sample-batteries')}
                if($mode -eq 'recent-dock'){$options+='--sample-recent'}
            }
            elseif($Forms){
                $n=$mode.Substring($mode.Length-1)
                $options+=@('--sample-windows',"--sample-form=$n")
                if($mode -like 'shape-*'){$options+='--forms';$pic='forms'}else{$pic='dock'}
            }
            elseif($Designs){
                if($mode -in 'snippets','colors'){$options+="--$mode";$pic='snippets'}
                elseif($mode -like 'bar-*'){
                    $n=[int]$mode.Substring(4)
                    $options+=@('--sample-windows',"--sample-design=$n")
                    $pic='dock'
                    if($n -eq 1){$options+='--taskbar';$pic='taskbar'}
                }else{
                    $n=if($mode -eq 'designs-classic'){1}elseif($mode -eq 'designs-creator'){5}else{3}
                    $options+=@('--designs',"--sample-design=$n")
                    $pic='designs'
                }
            }
            elseif($Insights){
                $options+='--insights'
                if($mode -eq 'insights-offline'){$options+='--offline-insights'}
                $pic='insights'
            }
            elseif($Quotas){
                $options+=@('--quotas','--sample-windows')
                if($mode -ne 'quotas-off'){$options+='--sample-quotas'}
                if($mode -eq 'quotas-stale'){$options+='--sample-stale'}
                $pic='quotas'
            }
            elseif($Feed){
                $options+=@('--sample-center','--sample-feed','--sample-windows')
                $pic='dock'
                if($mode -eq 'ticker'){$options+='--sample-pulse'}
                if($mode -eq 'feed-center'){$options+='--activity';$pic='center'}
                if($mode -eq 'feed-bar'){$options+='--taskbar';$pic='taskbar'}
            }
            elseif($mode -like 'shelf*'){$options+=@('--shelf','--sample-clips');if($mode -eq 'shelf-image'){$options+='--image-clip'};$pic='shelf'}
            elseif($mode -eq 'update-badge'){$options+=@('--taskbar','--sample-windows','--sample-update-badge');$pic='taskbar'}
            elseif($mode -eq 'usage'){$options+='--usage';$pic='usage'}
            elseif($mode -eq 'actions'){$options+='--actions';$pic='actions'}
            elseif($mode -eq 'docker'){$options+='--docker';$pic='docker'}
            elseif($mode -eq 'worktrees'){$options+='--worktrees';$pic='worktrees'}
            elseif($mode -eq 'updates'){$options+='--updates';$pic='updates'}
            elseif($mode -eq 'overview'){$options+=@('--sample-windows','--desktops');$pic='windows'}
            elseif($mode -eq 'strip'){$options+=@('--sample-displays','--sample-windows','--desktops');$pic='strip'}
            elseif($mode -eq 'island'){$options+=@('--island-reel','--live-reel','--sample-windows','--island-wide','--visual-media');$pic='live0'}
            elseif($mode -like 'layout-*'){$options+=@('--panel',"--$mode");$pic='home'}
            elseif($mode -in 'home','wallpaper'){$options+='--panel';$pic='home'}
            else{$options+=@('--activity','--sample-center',"--preview-$mode");$pic='center'}
        }
        $since=[DateTime]::UtcNow
        $log=Join-Path $dest "$scene.log"
        $child=Start-Process $binary -ArgumentList $options -WindowStyle Hidden -PassThru -RedirectStandardError $log
        if(!$child.WaitForExit(90000)){[void]$child.CloseMainWindow();throw "$scene timed out"}
        if($child.ExitCode){Get-Content $log -First 10;throw "$scene failed"}
        if($mode -eq 'reentry'){
            if(!(Select-String 'Deferred GPUI tick delivered exactly once' $log -Quiet)){throw 'Missing dispatch check'}
        }else{
            $source=Get-Item "target/$pic-preview.png"
            if($source.LastWriteTimeUtc -lt $since){throw "Stale image for $scene"}
            Copy-Item $source.FullName "$dest/$scene.png" -Force
            if($mode -in 'taskbar','compact'){
                Add-Type -AssemblyName System.Drawing
                $frame=[Drawing.Bitmap]::new($source.FullName)
                try {
                    $scale=if($mode -eq 'taskbar'){$frame.Height/634}else{$frame.Height/52}
                    $middle=[int]($frame.Width/2)
                    if($mode -eq 'taskbar' -and $frame.GetPixel(0,0).A -ne 0){throw 'Opaque dashboard corner'}
                    foreach($x in 0,1,$middle,($frame.Width-1)){
                        foreach($dy in 1,2,12){
                            if($frame.GetPixel($x,$frame.Height-$dy).A -ne 255){throw "Taskbar bleed at $x, $dy"}
                        }
                    }
                    if($mode -eq 'compact'){
                        foreach($x in 0,1,$middle,($frame.Width-1)){
                            foreach($y in 0,1,2){
                                if($frame.GetPixel($x,$y).A -ne 255){throw "Top edge bleed at $x, $y"}
                            }
                        }
                    }
                    if($mode -eq 'taskbar' -and $frame.Width -gt 1250*$scale){
                        $y=[int](260*$scale)
                        foreach($x in ($middle-[int](620*$scale)),($middle+[int](620*$scale))){
                            if($frame.GetPixel($x,$y).A -ne 0){throw 'Opaque dashboard wing'}
                        }
                        if(!$frame.GetPixel($middle,$y).A){throw 'Missing dashboard'}
                    }
                } finally {$frame.Dispose()}
            }
            if($mode -eq 'island'){
                $files=Get-Item 'target/live1-preview.png'
                if($files.LastWriteTimeUtc -lt $since){throw 'Stale operations preview'}
                Copy-Item $files.FullName "$dest/island-files.png" -Force
                $power=Get-Item 'target/live2-preview.png'
                if($power.LastWriteTimeUtc -lt $since){throw 'Stale power preview'}
                Copy-Item $power.FullName "$dest/island-power.png" -Force
                $agents=Get-Item 'target/live3-preview.png'
                if($agents.LastWriteTimeUtc -lt $since){throw 'Stale agent preview'}
                Copy-Item $agents.FullName "$dest/island-agents.png" -Force
                $meter=Get-Item 'target/frame-meter-preview.png'
                if($meter.LastWriteTimeUtc -lt $since){throw 'Stale timing preview'}
                if((Get-FileHash $meter.FullName).Hash -eq (Get-FileHash 'target/live6-preview.png').Hash){throw 'Meter and system panels were identical'}
                Copy-Item $meter.FullName "$dest/frame-meter.png" -Force
                $system=Get-Item 'target/live6-preview.png'
                if($system.LastWriteTimeUtc -lt $since){throw 'Stale telemetry preview'}
                Copy-Item $system.FullName "$dest/island-system.png" -Force
                $focus=Get-Item 'target/live5-preview.png'
                if($focus.LastWriteTimeUtc -lt $since){throw 'Stale focus preview'}
                Copy-Item $focus.FullName "$dest/island-focus.png" -Force
            }
            $hash=(Get-FileHash $source.FullName).Hash
            if ($checks.ContainsKey($hash)){throw "$scene repeated another frame"}
            $checks[$hash]=$scene
        }
        Write-Output "Passed $scene"
    }
    if($Forms){ & "$PSScriptRoot/check-forms.ps1" -Directory $dest }
    if($Materials -or $Drop -or $Dashboard -or $Overview -or $Launcher -or $Player -or $Updates -or $Taskbar -or $Worktrees -or $Import -or $Docker -or $StoreBoards -or $Store -or $Actions -or $Desktop -or $Forms -or $Designs -or $Insights -or $Quotas -or $Feed -or $Shelf -or $Usage){return}
    & "$PSScriptRoot/check-island-png.ps1" -Directory $dest
} finally {
    $env:LOCALAPPDATA=$previous
    Pop-Location
}
