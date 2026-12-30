# Supply locked release builds compiled with --features visual-tests.
param([Parameter(Mandatory)][string]$Before,[Parameter(Mandatory)][string]$After,[switch]$Pinned,[switch]$Timing,[switch]$Pacing)
$ErrorActionPreference='Stop'
$bins=@{before=(Resolve-Path $Before).Path;after=(Resolve-Path $After).Path}
$original=$env:RUSTBAR_PIN_FIXTURE
$previousHz=$env:RUSTBAR_HZ
$originalClock=$env:RUSTBAR_POOL_CLOCK
$versions=if($Pacing){@{before='0.3.6';after='0.3.7'}}elseif($Timing){@{before='0.3.5';after='0.3.6'}}elseif ($Pinned){@{before='0.3.4';after='0.3.5'}}else{@{before='0.3.3';after='0.3.4'}}
$prefix=if($Pacing){'pacing-'}elseif($Timing){'timing-'}elseif($Pinned){'dock-'}else{''}
Push-Location (Split-Path $PSScriptRoot -Parent)
try {
    $env:RUSTBAR_POOL_CLOCK='0'
    $env:RUSTBAR_HZ='120'
    $env:RUSTBAR_PIN_FIXTURE=if($Pinned -or $Timing -or $Pacing){'1'}else{'0'}
    foreach ($label in 'before','after') {
        $actual=(& $bins[$label] --version | Out-String).Trim()
        if ($actual -ne "RustBar $($versions[$label])"){throw "Unexpected version $actual"}
    }
    foreach ($n in 1..3) {
        $order=if ($n -eq 2) {@('after','before')} else {@('before','after')}
        foreach ($label in $order){
            Copy-Item -LiteralPath $bins[$label] -Destination target/rustbar-bench.exe -Force
            python scripts/measure-isolated.py --mode motion --reuse
            if ($LASTEXITCODE){throw 'Motion capture failed'}
            Copy-Item target/measure/motion/motion.csv "target/$prefix$label-$n.csv"
            Copy-Item target/measure/motion/machine.json "target/$prefix$label-$n.json"
            Write-Output "Captured $label $n"
        }
    }
    if($Timing -or $Pacing){
        # A separate 60 Hz check never contributes to the paired 120 Hz results.
        Copy-Item -LiteralPath $bins.after -Destination target/rustbar-bench.exe -Force
        $env:RUSTBAR_HZ='60'
        python scripts/measure-isolated.py --mode motion --reuse
        if($LASTEXITCODE){throw '60 Hz trace failed'}
        Copy-Item target/measure/motion/motion.csv "target/$($prefix)60.csv"
        Copy-Item target/measure/motion/machine.json "target/$($prefix)60.json"
        if ($Pacing) {
            $env:RUSTBAR_HZ='120'
            $env:RUSTBAR_POOL_CLOCK='1'
            python scripts/measure-isolated.py --mode motion --reuse
            if ($LASTEXITCODE){throw 'Pool clock control failed'}
            Copy-Item target/measure/motion/motion.csv target/pacing-pool.csv
            Copy-Item target/measure/motion/machine.json target/pacing-pool.json
            python -X utf8 scripts/island-report.py --record --pacing
        }else{python -X utf8 scripts/island-report.py --record --timing}
    }elseif($Pinned){python -X utf8 scripts/island-report.py --record --dock}else{python -X utf8 scripts/island-report.py --record}
    if ($LASTEXITCODE){throw 'Trace verification failed'}
}finally{$env:RUSTBAR_POOL_CLOCK=$originalClock;$env:RUSTBAR_HZ=$previousHz;$env:RUSTBAR_PIN_FIXTURE=$original;Pop-Location}
