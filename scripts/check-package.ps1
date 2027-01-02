# Verify every entry against the staged tree, then test the packaged SDK and host.
$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $meta=cargo metadata --locked --no-deps --format-version 1 | ConvertFrom-Json
    if ($LASTEXITCODE) {throw 'Cannot determine archive version'}
    $version=($meta.packages | Where-Object name -eq 'rustbar').version
    $dir=Join-Path $meta.target_directory "RustBar-$version-windows-x64"
    $hash=(Get-FileHash "$dir.zip").Hash.ToLowerInvariant()
    $expected="$hash  $(Split-Path $dir -Leaf).zip"
    if((Get-Content "$dir.zip.sha256" -Raw).Trim() -cne $expected){throw 'ZIP checksum mismatch'}
    $actual=& "$dir/rustbar.exe" --version | Out-String
    if ($LASTEXITCODE -or $actual.Trim() -cne "RustBar $version"){throw 'Executable version mismatch'}
    $zip=[IO.Compression.ZipFile]::OpenRead("$dir.zip")
    try {
        $required=@('install.ps1','rustbar.exe','README.md','ROADMAP.md','docs/PERFORMANCE.md','scripts/report.py','docs/benchmarks/motion/motion.csv','scripts/roadmap.ps1','examples/catalog.json','examples/themes.json','examples/publisher.hex','sdk/Cargo.lock','sdk/Cargo.toml','sdk/src/lib.rs','sdk/starter/src/lib.rs','sdk/starter/Cargo.toml','sdk/pulse.wasm','sdk/build.ps1')
        $catalog=(Get-Content examples/catalog.json -Raw|ConvertFrom-Json).payload|ConvertFrom-Json
        $required += @('docs/GLASS-TIMING.md','scripts/glass-timing.py','docs/screenshots/glass-clear.png','docs/benchmarks/glass-0.3.44/meter.txt','docs/benchmarks/glass-0.3.44/runs.json.gz')
        $required += @('docs/adr/0001-drop-pairing.json','docs/adr/0002-drop-receive.json','docs/adr/0003-frame-evidence.json','docs/adr/0004-update-integrity.json','docs/adr/0005-desktop-locales.json','docs/adr/README.md','docs/MATERIALS-TIMING.md','scripts/materials-timing.py','docs/benchmarks/materials-0.3.43/runs.json.gz','docs/screenshots/materials.png')
        $required += @('docs/DROP-TIMING.md','scripts/drop-timing.py','docs/benchmarks/drop-0.3.42/runs.json.gz','docs/screenshots/drop.png','docs/screenshots/drop-connected.png','docs/DROP.md')
        $required += @('docs/SMART-TIMING.md','scripts/smart-timing.py','docs/benchmarks/smart-0.3.41/runs.json.gz','docs/screenshots/performance.png')
        $required += @('docs/COLLECTION-TIMING.md','scripts/collection-timing.py','docs/benchmarks/collection-0.3.40/runs.json.gz','docs/screenshots/catalog-sdk.png','docs/screenshots/collection.png','docs/screenshots/collection-details.png','sdk/check-recipes.ps1','sdk/recipes/day_arc.rs','sdk/recipes/week_path.rs','sdk/recipes/load_gap.rs','docs/DAILY-COLLECTION.md')
        $required += @('docs/MARKETS-TIMING.md','scripts/markets-timing.py','docs/benchmarks/markets-0.3.39/runs.json.gz','docs/screenshots/markets.png')
        $required += @('docs/REMINDERS-TIMING.md','scripts/reminders-timing.py','docs/benchmarks/reminders-0.3.38/runs.json.gz','docs/screenshots/reminders.png')
        $required += @('docs/UTILITIES-TIMING.md','scripts/utilities-timing.py','docs/benchmarks/utilities-0.3.37/runs.json.gz','docs/screenshots/utilities.png','docs/screenshots/awake.png')
        $required += @('docs/WORLD-TIMING.md','scripts/world-timing.py','docs/benchmarks/world-0.3.36/runs.json.gz','docs/screenshots/world.png','docs/screenshots/zones.png')
        $required += @('docs/PLANNER-TIMING.md','scripts/planner-timing.py','docs/benchmarks/planner-0.3.35/runs.json.gz','docs/screenshots/planner.png','docs/screenshots/bill-editor.png')
        $required += @('docs/PULSE-TIMING.md','scripts/pulse-timing.py','docs/benchmarks/pulse-0.3.34/runs.json.gz','docs/screenshots/pulse.png')
        $required += @('docs/SCREEN-TIME-TIMING.md','scripts/screen-time-timing.py','docs/benchmarks/screen-time-0.3.33/runs.json.gz','docs/screenshots/screen-time.png','docs/screenshots/time-week.png','docs/screenshots/time-privacy.png')
        $required += @('docs/WORK-SETS-TIMING.md','scripts/work-sets-timing.py','docs/benchmarks/work-sets-0.3.32/runs.json.gz','docs/screenshots/work-sets.png')
        $required += @('docs/CONTROLS-TIMING.md','scripts/controls-timing.py','docs/benchmarks/controls-0.3.31/runs.json.gz','docs/screenshots/quick-controls.png')
        $required += @('docs/CALENDAR-TIMING.md','scripts/calendar-timing.py','docs/benchmarks/calendar-0.3.30/runs.json.gz','docs/screenshots/schedule.png')
        $required += @('docs/DESKTOP-TIMING.md','scripts/desktop-timing.py','docs/benchmarks/desktop-0.3.29/runs.json.gz','docs/screenshots/recent.png','docs/screenshots/recent-dock.png','docs/screenshots/pull-grip.png','docs/screenshots/batteries.png')
        $required += @('docs/FORMS-TIMING.md','scripts/forms-timing.py','scripts/check-forms.ps1','docs/benchmarks/forms-0.3.28/runs.json.gz','docs/screenshots/form-0.png','docs/screenshots/form-1.png','docs/screenshots/form-2.png','docs/screenshots/form-3.png','docs/screenshots/form-4.png','docs/screenshots/shape-0.png','docs/screenshots/shape-1.png','docs/screenshots/shape-2.png','docs/screenshots/shape-3.png','docs/screenshots/shape-4.png')
        $required += @('docs/DESIGNS-TIMING.md','scripts/designs-timing.py','docs/benchmarks/designs-0.3.27/runs.json.gz','docs/screenshots/snippets.png','docs/screenshots/colors.png','docs/screenshots/designs.png','docs/screenshots/designs-classic.png','docs/screenshots/designs-creator.png','docs/screenshots/bar-0.png','docs/screenshots/bar-1.png','docs/screenshots/bar-2.png','docs/screenshots/bar-3.png','docs/screenshots/bar-4.png','docs/screenshots/bar-5.png','docs/screenshots/bar-6.png','docs/screenshots/bar-7.png','docs/screenshots/bar-8.png','docs/screenshots/bar-9.png')
        $required += @('docs/INSIGHTS-TIMING.md','scripts/insights-timing.py','docs/benchmarks/insights-0.3.26/runs.json.gz','docs/screenshots/insights.png','docs/screenshots/insights-offline.png')
        $required += @('docs/QUOTA-TIMING.md','scripts/quota-timing.py','scripts/quota.ps1','scripts/test-quotas.ps1','docs/benchmarks/quota-0.3.25/runs.json.gz','docs/screenshots/island-quotas.png','docs/screenshots/quotas-stale.png','docs/screenshots/quotas-off.png')
        $required += @('docs/TICKER-TIMING.md','scripts/ticker-timing.py','docs/benchmarks/ticker-0.3.24/runs.json.gz','docs/screenshots/ticker.png','docs/screenshots/badges.png','docs/screenshots/feed-center.png','docs/screenshots/feed-bar.png')
        $required += @('docs/SHELF-TIMING.md','scripts/shelf-timing.py','docs/benchmarks/shelf-0.3.23/runs.json.gz','docs/screenshots/shelf.png','docs/screenshots/shelf-image.png','docs/screenshots/update-badge.png')
        $required += @('docs/PACING-CLOCK.md','scripts/pacing-clock-report.py','docs/benchmarks/pacing-0.3.22/runs.json.gz','docs/screenshots/frame-meter.png','examples/frame-sample.json')
        $required += @('docs/WAKE.md','scripts/wake-report.py','docs/benchmarks/wake-0.3.21/runs.json.gz','docs/screenshots/publisher-proof.png')
        $required += @('docs/HANDOFF.md','scripts/handoff-report.py','docs/benchmarks/handoff-0.3.20/runs.json.gz','docs/screenshots/usage.png','examples/usage.json')
        $required += @('docs/GROUPS.md','scripts/groups-report.py','docs/benchmarks/groups-0.3.19/runs.json.gz')
        $required += @('docs/GOVERNOR.md','scripts/governor-report.py','docs/screenshots/actions.png','docs/benchmarks/governor-0.3.18/runs.json.gz','docs/benchmarks/governor-0.3.18/before.csv','docs/benchmarks/governor-0.3.18/off.csv','docs/benchmarks/governor-0.3.18/restored.csv')
        $required += @('docs/SCHEDULER.md','scripts/scheduler-report.py','docs/screenshots/catalog-data.png','docs/screenshots/catalog-wasm.png','docs/screenshots/store-details.png','docs/screenshots/island-agents.png','docs/benchmarks/scheduler-0.3.17/runs.json.gz','docs/benchmarks/scheduler-0.3.17/scheduler.csv')
        $required += @('docs/PHASE.md','scripts/phase-report.py','scripts/clock-control.cpp','docs/screenshots/docker.png','docs/screenshots/island-system.png','docs/benchmarks/phase-0.3.16/runs.json.gz','docs/benchmarks/phase-0.3.16/timer.json','docs/benchmarks/phase-0.3.16/cores-active.csv','docs/benchmarks/phase-0.3.16/cores-closed.csv')
        $required += @('docs/QUEUE.md','scripts/queue-report.py','docs/screenshots/import.png','docs/screenshots/worktrees.png','docs/benchmarks/queue-0.3.15/runs.json.gz','docs/benchmarks/queue-0.3.15/timer.json','scripts/test-clock-floor.ps1')
        $required += @('docs/DISPATCH.md','scripts/dispatch-report.py','scripts/test-live-glass.ps1','docs/benchmarks/dispatch-0.3.14/runs.json.gz')
        $required += @('docs/DELIVERY.md','scripts/delivery-report.py','docs/screenshots/updates.png','docs/screenshots/taskbar.png','docs/benchmarks/delivery-0.3.13/runs.json.gz','packaging/update-public.hex')
        $required += @('docs/PIPELINE.md','scripts/pipeline-report.py','docs/screenshots/island-files.png','docs/benchmarks/pipeline-0.3.12/runs.json.gz','docs/benchmarks/pipeline-0.3.12/clean.json.gz','docs/benchmarks/pipeline-0.3.12/readback.json.gz')
        $required += @('docs/CLOCK.md','scripts/clock-report.py','docs/screenshots/halo.png','docs/screenshots/horizon.png','docs/screenshots/player-motion.webp','docs/benchmarks/clock-0.3.11/runs.json.gz','vendor/gpui_platform_windows/RUSTBAR.md','vendor/gpui_platform_windows/LICENSE-APACHE')
        $required += @('docs/INTERVALS.md','scripts/interval-report.py','docs/screenshots/fallback.png')
        foreach($sample in 'native.csv','native.json','marked.csv','marked.json','output.csv','paint.csv'){$required += "docs/benchmarks/output-0.3.10/$sample","docs/benchmarks/output-0.3.10/standby/$sample"}
        $required += @('docs/OUTPUT.md','scripts/output-report.py','docs/screenshots/overview.png')
        foreach($sample in 'native.csv','native.json','marked.csv','marked.json','output.csv'){$required += "docs/benchmarks/output-0.3.9/$sample"}
        $required += @('docs/PRESENTATION.md','scripts/presentation-report.py','docs/screenshots/layout-100.png','docs/screenshots/layout-150.png','docs/screenshots/layout-200.png')
        foreach($sample in 'initial.json.gz','blank.json','dxgi.csv','native.csv','run-1.csv','run-2.csv','run-3.csv','run-1.json','run-2.json','run-3.json'){$required += "docs/benchmarks/presentation-0.3.8/$sample"}
        $required+=@('docs/RELEASING.md','docs/ISLAND.md','docs/DOCK.md','docs/TIMING.md','docs/PACING.md','docs/NATIVE.md','docs/benchmarks/pacing-0.3.7/traces.json.gz','scripts/native-report.py','docs/screenshots/versions.png','docs/benchmarks/native-0.3.7/default.csv','docs/benchmarks/native-0.3.7/default.json','docs/benchmarks/native-0.3.7/fixed.csv','docs/benchmarks/native-0.3.7/fixed.json','docs/benchmarks/timing-0.3.6/traces.json.gz','docs/screenshots/island-power.png','docs/benchmarks/dock-0.3.5/traces.json.gz','docs/screenshots/island-motion.webp','docs/benchmarks/island-0.3.4/traces.json.gz','scripts/island-report.py')
        foreach($doc in 'README.md','PLUGINS.md'){
            $images=[regex]::Matches((Get-Content $doc -Raw),'docs/screenshots/[a-z0-9-]+\.png')
            if(!$images.Count){throw "Missing screenshots in $doc"}
            $required+=$images.Value
        }
        foreach ($name in $catalog.files.psobject.Properties.Name) {$required+="examples/plugins/$name"}
        foreach ($name in $required) {if (!$zip.GetEntry($name)){throw "Missing $name"}}
        $seen=@{}
        foreach ($entry in $zip.Entries) {
            $name=$entry.FullName
            if ($name -match '(^/|\\|:|(^|/)\.\.?(/|$))' -or $seen.ContainsKey($name) -or $entry.Length -eq 0) {throw "Invalid entry $name"}
            $seen[$name]=$true
            $stream=$entry.Open()
            try {
                if ((Get-FileHash -InputStream $stream).Hash -ne (Get-FileHash -LiteralPath (Join-Path $dir $name)).Hash){throw "Mismatch in $name"}
            } finally {$stream.Dispose()}
        }
        Write-Output "Verified $($seen.Count) portable files"
    } finally {$zip.Dispose()}
    & ./sdk/build.ps1 -HostPath "$dir/rustbar.exe"
    & "$dir/sdk/check-recipes.ps1" -HostPath "$dir/rustbar.exe"
    foreach ($name in 'day_arc','week_path','load_gap'){
        $check=Start-Process -FilePath "$dir/rustbar.exe" -WindowStyle Hidden -ArgumentList @('--check-widget',('"{0}"' -f "$dir/examples/plugins/$name.wasm")) -PassThru -Wait
        if ($check.ExitCode) {throw "Packaged $name failed host validation"}
    }
    $starter=Start-Process -FilePath "$dir/rustbar.exe" -WindowStyle Hidden -ArgumentList @('--check-widget',('"{0}"' -f "$dir/sdk/pulse.wasm")) -PassThru -Wait
    if ($starter.ExitCode) {throw 'Packaged starter failed host validation'}
} finally {Pop-Location}
