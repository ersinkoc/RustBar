# Capture the same forced workload as the archived six-pin baseline.
param([string]$Binary='target/rustbar-visual.exe')
$ErrorActionPreference='Stop'
$dest='target/presentation'
New-Item $dest -ItemType Directory -Force | Out-Null
if(Get-Process rustbar,rustbar-bench -ErrorAction SilentlyContinue){throw 'Close the dock first'}
if((& $Binary --version | Out-String).Trim() -ne 'RustBar 0.3.8'){throw 'Expected a 0.3.8 visual build'}
Copy-Item $Binary target/rustbar-bench.exe -Force
$old=@($env:RUSTBAR_HZ,$env:RUSTBAR_PIN_FIXTURE,$env:RUSTBAR_POOL_CLOCK)
try {
    $env:RUSTBAR_HZ='120'
    $env:RUSTBAR_PIN_FIXTURE='1'
    $env:RUSTBAR_POOL_CLOCK='0'
    foreach ($n in 1..3) {
        python scripts/measure-isolated.py --mode motion --reuse
        if($LASTEXITCODE){throw 'Failed motion run'}
        Copy-Item target/measure/motion/motion.csv "$dest/run-$n.csv"
        Copy-Item target/measure/motion/machine.json "$dest/run-$n.json"
    }
}finally{
    $env:RUSTBAR_HZ,$env:RUSTBAR_PIN_FIXTURE,$env:RUSTBAR_POOL_CLOCK=$old
}
