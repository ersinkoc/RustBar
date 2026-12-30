# Run with python scripts/measure-isolated.py --mode portable on Windows.
$ErrorActionPreference='Stop'
if ($env:RUSTBAR_PRIVATE_BENCH -ne '1') {throw 'Use the private desktop runner'}
Add-Type -Name TrayProbe -Namespace RustBar -MemberDefinition '
    [DllImport("user32.dll",CharSet=CharSet.Unicode)]
    public static extern IntPtr FindWindow(string cls,IntPtr title);
    [DllImport("user32.dll")]
    public static extern uint GetWindowThreadProcessId(IntPtr handle,out uint pid);'
function Get-TrayOwner([string]$ClassName) {
    $window=[RustBar.TrayProbe]::FindWindow($ClassName,[IntPtr]::Zero)
    [uint32]$owner=0
    if($window -ne [IntPtr]::Zero){[void][RustBar.TrayProbe]::GetWindowThreadProcessId($window,[ref]$owner)}
    return $owner
}
if ((Get-TrayOwner 'Shell_TrayWnd') -or (Get-TrayOwner 'RustBar_TrayHost')){throw 'The desktop already has a shell'}
$version=& "$PSScriptRoot/version.ps1"
$root=Split-Path $PSScriptRoot -Parent
$zip=Join-Path $root "target/RustBar-$version-windows-x64.zip"
$test=Join-Path $env:TEMP ("RustBar QA Ω "+[guid]::NewGuid().ToString('N'))
$app=Join-Path $test 'Portable build'
[IO.Compression.ZipFile]::ExtractToDirectory($zip,$app)
$hostPath=Join-Path $app 'rustbar.exe'
& "$app/sdk/build.ps1" -HostPath $hostPath
# The runner is disposable. New profile directories belong only to this worker.
$env:USERPROFILE=Join-Path $test 'Clean profile'
$env:APPDATA=Join-Path $env:USERPROFILE 'AppData/Roaming'
$env:LOCALAPPDATA=Join-Path $env:USERPROFILE 'AppData/Local'
New-Item -ItemType Directory -Path $env:APPDATA,$env:LOCALAPPDATA |Out-Null
$settings=Join-Path $env:LOCALAPPDATA 'RustBar/settings.json'
if(Test-Path $settings){throw 'Settings already exist'}
foreach($pass in 1,2){
    $child=Start-Process $hostPath -WorkingDirectory $app -WindowStyle Hidden -ArgumentList '--auto','--no-downloads','--no-audio','--panel' -PassThru -RedirectStandardError "$test/start-$pass.log"
    try {
        for ($i=0;$i -lt 150;$i++){
            Start-Sleep -Milliseconds 100
            $child.Refresh()
            if($child.HasExited){throw "Early exit. See $test/start-$pass.log"}
            if($child.MainWindowHandle -ne 0 -and (Get-TrayOwner 'Shell_TrayWnd') -eq $child.Id){break}
        }
        Write-Output "Child $($child.Id), window $($child.MainWindowHandle), direct $(Get-TrayOwner 'RustBar_TrayHost'), standard $(Get-TrayOwner 'Shell_TrayWnd')"
        if(!$child.MainWindowHandle -or !$child.Responding){throw 'Missing or unresponsive window'}
        foreach($class in 'RustBar_TrayHost','Shell_TrayWnd'){
            if((Get-TrayOwner $class) -ne $child.Id){throw "Wrong tray owner for $class"}
        }
        if(Test-Path $settings){
            $prefs=Get-Content $settings -Raw|ConvertFrom-Json
            if($prefs.language -ne 0){throw 'Expected English'}
        }
        if($pass -eq 2 -and $prefs.tasks[0] -ne 'Portable test'){throw 'Preferences lost'}
    }finally{
        if(!$child.HasExited){[void]$child.CloseMainWindow();if(!$child.WaitForExit(6000)){throw 'Shutdown timeout'}}
    }
    if($child.ExitCode -ne 0 -or (Get-TrayOwner 'Shell_TrayWnd') -or (Get-TrayOwner 'RustBar_TrayHost')){throw 'Unclean shutdown'}
    if($pass -eq 1){
        New-Item -ItemType Directory -Force (Split-Path $settings -Parent)|Out-Null
        @{language=0;tasks=@('Portable test')}|ConvertTo-Json|Set-Content $settings -Encoding utf8NoBOM
    }
    Write-Output "Portable pass $pass verified startup, automatic fallback and clean exit"
}
& "$PSScriptRoot/test-recovery.ps1" -HostPath $hostPath
