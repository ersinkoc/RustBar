# Windows x64, PowerShell 7. A single dock runs at a time.
param([ValidateSet("visible","hidden","motion","all")]$Mode="all",[switch]$Reuse)
$ErrorActionPreference='Stop'
$root=Split-Path $PSScriptRoot -Parent
$oldProfile=$env:LOCALAPPDATA
$oldTrace=$env:RUSTBAR_TRACE
Push-Location $root
try {
    if (Get-Process rustbar,rustbar-bench -ErrorAction SilentlyContinue) {throw 'Close the running dock first'}
    $binary=Join-Path $root 'target/rustbar-bench.exe'
    if (!$Reuse) {
        cargo build --locked --release --features visual-tests -j 2
        if ($LASTEXITCODE) {throw 'Benchmark build failed'}
        Copy-Item target/release/rustbar.exe $binary -Force
    }
    $base=Join-Path $root 'target/measure'
    foreach ($case in @('visible','hidden','motion')) {
        if ($Mode -ne 'all' -and $case -ne $Mode) {continue}
        $env:RUSTBAR_TRACE=Join-Path $base $case
        $env:LOCALAPPDATA=Join-Path $env:RUSTBAR_TRACE ("profile-"+[guid]::NewGuid().ToString("N"))
        New-Item -ItemType Directory -Force "$env:LOCALAPPDATA/RustBar"|Out-Null
        $info=@{privateDesktop=($env:RUSTBAR_PRIVATE_BENCH -eq '1');cpu=(Get-CimInstance Win32_Processor|Select-Object -First 1).Name;threads=[Environment]::ProcessorCount;gpu=(Get-CimInstance Win32_VideoController|Where-Object CurrentRefreshRate|Select-Object Name,CurrentRefreshRate,CurrentHorizontalResolution,CurrentVerticalResolution);os=[Environment]::OSVersion.Version.ToString();build=(Get-FileHash $binary).Hash;time=[datetime]::UtcNow}
        if ($case -eq 'motion' -and $env:RUSTBAR_PIN_FIXTURE -eq '1') {
            # Populate the dock even on a desktop with no other application windows.
            $pins=@('explorer.exe','System32/cmd.exe','System32/notepad.exe','System32/Taskmgr.exe','System32/mstsc.exe','System32/charmap.exe') | ForEach-Object {
                (Get-Item -LiteralPath (Join-Path $env:SystemRoot $_)).FullName
            }
            @{language=0;motion=$true;pins=$pins}|ConvertTo-Json|Set-Content "$env:LOCALAPPDATA/RustBar/settings.json"
            $info.pins=$pins.Count
        }
        $info|ConvertTo-Json -Depth 4|Set-Content "$env:RUSTBAR_TRACE/machine.json"
        $options=@('--standalone','--no-downloads','--no-audio','--bottom','--orbit')
        if ($case -eq 'motion') {$options+='--bench-motion'} else {$options+='--bench-idle'}
        if ($case -eq 'motion' -and $env:RUSTBAR_POOL_CLOCK -eq '1') {$options+='--pool-clock'}
        if ($case -eq 'motion' -and $env:RUSTBAR_HZ -eq '60') {$options+='--bench-60'}
        if ($case -eq 'hidden') {$options+='--auto-hide'} else {$options+='--show-dock'}
        $output=if ($case -eq 'motion') {'motion.csv'} else {'idle.csv'}
        $traceFile=Join-Path $env:RUSTBAR_TRACE $output
        if(Test-Path -LiteralPath $traceFile){Move-Item -LiteralPath $traceFile -Destination "$traceFile.previous" -Force}
        $p=Start-Process $binary -ArgumentList $options -WindowStyle Hidden -PassThru -RedirectStandardError "$env:RUSTBAR_TRACE/error.log"
        try{
            if ($case -eq 'motion') {
                if (!$p.WaitForExit(60000) -or $p.ExitCode -ne 0){throw 'Motion trace failed'}
                if (!(Test-Path "$env:RUSTBAR_TRACE/motion.csv")) {throw 'No trace was captured'}
                continue
            }
            Start-Sleep -Seconds 15
            $clock=[Diagnostics.Stopwatch]::StartNew()
            $samples=for ($i=0;$i -le 60;$i++) {
                $wait=5000*$i-$clock.ElapsedMilliseconds
                if ($wait -gt 0){Start-Sleep -Milliseconds $wait}
                $p.Refresh()
                if ($p.HasExited){throw "Dock exited during $case"}
                $sec=$clock.Elapsed.TotalSeconds
                $cpu=$p.TotalProcessorTime.TotalSeconds
                $ws=$p.WorkingSet64
                $private=$p.PrivateMemorySize64
                $gpu=Get-CimInstance Win32_PerfRawData_GPUPerformanceCounters_GPUEngine -Filter "Name LIKE 'pid_$($p.Id)_%'" | Where-Object {$_.Name.StartsWith("pid_$($p.Id)_")}
                $ticks=($gpu|Measure-Object -Property RunningTime -Sum).Sum
                [PSCustomObject]@{sec=$sec;cpu=$cpu;working=$ws;private=$private;gpu100ns=$ticks;engines=@($gpu).Count}
                if ($i%12 -eq 0) {Write-Host "$case $i/60"}
            }
            $samples|Export-Csv "$env:RUSTBAR_TRACE/idle.csv" -NoTypeInformation
        }finally {
            if (!$p.HasExited){[void]$p.CloseMainWindow();if(!$p.WaitForExit(5000)){throw "Dock did not close"}}
        }
    }
}finally {
    $env:LOCALAPPDATA=$oldProfile
    $env:RUSTBAR_TRACE=$oldTrace
    Pop-Location
}
