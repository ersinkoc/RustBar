# Windows 11 UI integration test. Only run with the private desktop runner.
$ErrorActionPreference='Stop'
if($env:RUSTBAR_PRIVATE_BENCH -ne '1'){throw 'Use python scripts/measure-isolated.py --mode history'}
$root=Split-Path $PSScriptRoot -Parent
$version=& "$PSScriptRoot/version.ps1"
$exe=Join-Path $root "target/RustBar-$version-windows-x64/rustbar.exe"
$test=cargo test --locked --release --no-run --message-format=json | ForEach-Object {$_ | ConvertFrom-Json} |
    Where-Object {$_.executable -and $_.target.name -eq 'rustbar'} | Select-Object -Last 1
if(!$test.executable){throw 'Missing fixture generator'}
$env:LOCALAPPDATA=Join-Path $env:TEMP ("RustBar-History-"+[guid]::NewGuid().ToString('N'))
$env:RUSTBAR_HISTORY_FIXTURE=$env:LOCALAPPDATA
$settings=Join-Path $env:LOCALAPPDATA 'RustBar/settings.json'
$plugin=Join-Path $env:LOCALAPPDATA 'RustBar/plugins/headroom.wasm'
$archive=Join-Path $env:LOCALAPPDATA 'RustBar/plugins/.versions/headroom.wasm'
$seed=Start-Process -FilePath $test.executable -ArgumentList 'publisher::tests::history_fixture','--exact','--ignored','--nocapture' -WindowStyle Hidden -Wait -PassThru -RedirectStandardOutput 'target/history-seed.log' -RedirectStandardError 'target/history-errors.log'
Get-Content target/history-seed.log,target/history-errors.log
if($seed.ExitCode -or !(Test-Path "$env:LOCALAPPDATA/fixture.json")){throw 'Six-update fixture failed'}
$hashes=Get-Content "$env:LOCALAPPDATA/fixture.json" -Raw|ConvertFrom-Json
function Read-HistoryPreferences {Get-Content -LiteralPath $settings -Raw|ConvertFrom-Json}
function Assert-HistoryState([int]$index,[bool]$paused,[bool]$approved){
    $prefs=Read-HistoryPreferences
    if($prefs.store_receipts.'headroom.wasm' -ne $hashes[$index] -or (Get-FileHash $plugin).Hash -ne $hashes[$index]){throw "Installed version mismatch ($index)"}
    if(($prefs.held_widgets -contains 'headroom.wasm') -ne $paused){throw 'Wrong pause state'}
    if(($prefs.wasm_grants.'plugin/wasm:headroom' -eq $hashes[$index]) -ne $approved -or ($prefs.disabled_plugins -contains 'plugin/wasm:headroom') -eq $approved){throw 'Wrong grant state'}
    if(!$approved -and $prefs.wasm_grants.'plugin/wasm:headroom'){throw 'Stale grant retained'}
    $history=@($prefs.versions.'headroom.wasm')
    if($history.Count -ne 5 -or $history[0] -ne $hashes[11-$index] -or $history -contains $hashes[0]){throw 'Wrong history order'}
    foreach($hash in $history){
        if((Get-FileHash "$archive/$hash").Hash -ne $hash){throw 'Missing or invalid backup'}
    }
    if(Test-Path "$archive/$($hashes[0])"){throw 'Oldest backup was not pruned'}
}
Add-Type -Name HistoryUI -Namespace RustBar -MemberDefinition '
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h,uint msg,IntPtr wp,IntPtr lp);
    public static void Click(IntPtr h,uint pid,int x,int y){
        uint owner;
        GetWindowThreadProcessId(h,out owner);
        if(owner!=pid)throw new Exception("Test window changed");
        double s=GetDpiForWindow(h)/96.0;
        var point=new IntPtr(((int)Math.Round(y*s)<<16)|(int)Math.Round(x*s));
        foreach(uint msg in new uint[]{512,513,514}){
            if(!PostMessageW(h,msg,new IntPtr(msg==513?1:0),point))throw new Exception("Test dispatch failed");
            System.Threading.Thread.Sleep(65);
        }
    }'
function Select-HistoryAction([int]$X,[int]$Y){
    $child.Refresh()
    [RustBar.HistoryUI]::Click($child.MainWindowHandle,$child.Id,$X,$Y)
    Start-Sleep -Milliseconds 650
}
Assert-HistoryState 6 $false $true
"Verified six managed replacements and five retained backups"
foreach($pass in 1..3){
    $child=Start-Process $exe -ArgumentList '--standalone','--no-downloads','--no-audio','--versions' -WindowStyle Hidden -PassThru -RedirectStandardError "$env:LOCALAPPDATA/window-$pass.log"
    try {
        Start-Sleep -Seconds 4
        $child.Refresh()
        if($child.HasExited -or $child.MainWindowTitle -ne 'RustBar'){throw 'Missing history window'}
        switch ($pass) {
            1 {
                Select-HistoryAction 1134 262
                Assert-HistoryState 6 $false $true
                Select-HistoryAction 1134 262
                for($i=0;$i -lt 40 -and (Read-HistoryPreferences).store_receipts.'headroom.wasm' -ne $hashes[5];$i++){Start-Sleep -Milliseconds 100}
                Assert-HistoryState 5 $true $false
                'Confirmed rollback, paused updates and revoked the previous grant'
            }
            2 {
                Assert-HistoryState 5 $true $false
                Select-HistoryAction 1125 212
                Assert-HistoryState 5 $false $false
                Select-HistoryAction 962 212
                Assert-HistoryState 5 $false $false
                Select-HistoryAction 282 439
                Assert-HistoryState 5 $false $true
                'Resumed updates, reviewed permissions and granted the restored digest'
            }
            3 {
                Assert-HistoryState 5 $false $true
                'Verified receipt, history, resume and approval after restart'
            }
        }
    }finally{
        if(!$child.HasExited){[void]$child.CloseMainWindow();if(!$child.WaitForExit(6000)){$child.Kill();throw 'Shutdown timeout'}}
    }
}
