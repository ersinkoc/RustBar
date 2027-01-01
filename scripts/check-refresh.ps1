# This probe does not change Windows settings.
param([string]$Binary='target/rustbar-visual.exe',[switch]$ObserveOutput,[switch]$EventClock,[switch]$QueueClock)
if($EventClock -and $QueueClock){throw "Select one clock"}
$ErrorActionPreference='Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
public static class NativeRate {
 [StructLayout(LayoutKind.Explicit,Size=220)]
 public struct Mode {
    [FieldOffset(68)] public ushort size;
    [FieldOffset(72)] public uint fields;
    [FieldOffset(76)] public int x;
    [FieldOffset(80)] public int y;
    [FieldOffset(168)] public int bits;
    [FieldOffset(172)] public int width;
    [FieldOffset(176)] public int height;
    [FieldOffset(180)] public int flags;
    [FieldOffset(184)] public int hz;
 }
 [StructLayout(LayoutKind.Sequential)] struct Rect {public int left,top,right,bottom;}
 [StructLayout(LayoutKind.Sequential,CharSet=CharSet.Unicode)]
 struct Adapter {
    [MarshalAs(UnmanagedType.ByValTStr,SizeConst=32)] public string name;
    public uint handle,low,high,source;
 }
 [StructLayout(LayoutKind.Sequential)] struct Blank {public uint adapter,device,source;}
 [DllImport("gdi32.dll")] static extern int D3DKMTOpenAdapterFromGdiDisplayName(ref Adapter a);
 [DllImport("gdi32.dll")] static extern int D3DKMTWaitForVerticalBlankEvent(ref Blank wait);
 [DllImport("gdi32.dll")] static extern int D3DKMTCloseAdapter(ref uint h);
 [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out Rect r);
 [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr c);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern bool EnumDisplaySettingsExW(string device,int mode,ref Mode m,uint flags);

 public static Mode Read(string name){
    Mode m=new Mode{size=220};
    if(!EnumDisplaySettingsExW(name,-1,ref m,0))throw new Exception("No display");
    return m;
 }
 public static bool OnDisplay(IntPtr h,Mode m){
    IntPtr old=SetThreadDpiAwarenessContext(new IntPtr(-4));
    try{Rect r; return GetWindowRect(h,out r)&&r.left>=m.x&&r.right<=m.x+m.width&&r.top>=m.y&&r.bottom<=m.y+m.height;}
    finally{SetThreadDpiAwarenessContext(old);}
 }
 public static double[] Sample(string name){
    var a=new Adapter{name=name};
    if(D3DKMTOpenAdapterFromGdiDisplayName(ref a)!=0)throw new Exception("No monitor adapter");
    try {
      var wait=new Blank{adapter=a.handle,source=a.source};
      var t=Stopwatch.StartNew(); double last=0;
      var ms=new double[120];
      for(int i=-1;i<ms.Length;i++){
        if(D3DKMTWaitForVerticalBlankEvent(ref wait)!=0)throw new Exception("VBlank unavailable");
        double now=t.Elapsed.TotalMilliseconds;
        if(i>=0) ms[i]=now-last;
        last=now;
      }
      return ms;
    }finally{D3DKMTCloseAdapter(ref a.handle);}
 }
}
"@
$screens=[Windows.Forms.Screen]::AllScreens
if($screens.Count -ne 2){throw 'Use two displays with the secondary set to 120 Hz'}
$screen=$screens|Where-Object {!$_.Primary}
$name=$screen.DeviceName
$before=[NativeRate]::Read($name)
if($before.hz -ne 120){throw 'This read-only test needs a 120 Hz secondary display'}
$exe=(Resolve-Path $Binary).Path
if(Get-Process ([IO.Path]::GetFileNameWithoutExtension($exe)) -ErrorAction SilentlyContinue){throw 'Close the existing probe before this test'}
$dir=Join-Path $PWD ('target/native-'+[Guid]::NewGuid().ToString('N'))
$previousProfile=$env:LOCALAPPDATA
$previousTrace=$env:RUSTBAR_TRACE
$child=$null
$reader=$null
try{
    $env:LOCALAPPDATA="$dir/profile"
    $env:RUSTBAR_TRACE=$dir
    New-Item -ItemType Directory -Force "$env:LOCALAPPDATA/RustBar"|Out-Null
    $pins=@('explorer.exe','System32/cmd.exe','System32/notepad.exe','System32/Taskmgr.exe','System32/mstsc.exe','System32/charmap.exe')|ForEach-Object {(Get-Item (Join-Path $env:SystemRoot $_)).FullName}
    # The scripted lens replaces physical pointer input during this active test.
    @{language=0;screen=1;motion=$true;smart=@{idle=$false};pins=$pins}|ConvertTo-Json|Set-Content "$env:LOCALAPPDATA/RustBar/settings.json"
    $launch=@('--standalone','--no-downloads','--no-audio','--bottom','--show-dock','--bench-native')
    if($ObserveOutput){$launch+='--output-marker'}
    if($EventClock){$launch+='--event-clock'}
    if($QueueClock){$launch+='--queue-clock'}
    $child=Start-Process $exe -ArgumentList $launch -WindowStyle Hidden -PassThru -RedirectStandardError "$dir/error.log"
    # Allow slow process startup without changing the 12-second capture.
    for($i=0;$i -lt 120;$i++){
        if($child.HasExited){throw "Probe exited before placement in $dir"}
        Start-Sleep -Milliseconds 50
        $child.Refresh()
        if($child.MainWindowHandle -and [NativeRate]::OnDisplay($child.MainWindowHandle,$before)){break}
    }
    if(![NativeRate]::OnDisplay($child.MainWindowHandle,$before)){throw 'Window outside approved display'}

    # Start sampling during warm-up so process startup does not hide early markers.
    if($ObserveOutput){
        $reader=Start-Process 'target/output-reader.exe' -WindowStyle Hidden -PassThru -ArgumentList @($child.Id,$child.MainWindowHandle.ToInt64(),$name,("`"$dir/output.csv`"")) -RedirectStandardError "$dir/reader.log"
    }
    Start-Sleep -Milliseconds 650
    $during=[NativeRate]::Read($name)
    if($during.hz -ne 120 -or $during.width -ne $before.width -or $during.height -ne $before.height){throw 'Unsupported live configuration'}
    "Confirmed $($during.width)x$($during.height) at $($during.hz) Hz"
    $samples=[NativeRate]::Sample($name)
    $samples|ConvertTo-Json|Set-Content "$dir/blank.json"
    if(![NativeRate]::OnDisplay($child.MainWindowHandle,$during)){throw 'Window relocated'}
    if(!$child.WaitForExit(22000) -or $child.ExitCode){throw 'Native callback run failed'}
    if($reader -and (!$reader.WaitForExit(5000) -or $reader.ExitCode)){throw "Output reader failed in $dir"}
}finally{
    if($reader -and !$reader.HasExited){$reader.Kill()}
    $env:LOCALAPPDATA=$previousProfile
    $env:RUSTBAR_TRACE=$previousTrace
    if($child -and !$child.HasExited){
        [void]$child.CloseMainWindow()
        if(!$child.WaitForExit(4000)){$child.Kill()}
    }
}
if($ObserveOutput){
    $ids=@(Import-Csv "$dir/output.csv" | Where-Object {[int]$_.id -gt 0})
    if(!$ids.Count -or !(Test-Path "$dir/paint.csv")){throw "Missing decoded output markers or paint trace in $dir"}
}
if(!(Test-Path "$dir/native.csv")){throw 'Missing callback trace. Use a visual-tests binary'}
if(Test-Path "$dir/dxgi.csv"){
    $samples=Import-Csv "$dir/dxgi.csv"
    if(!($samples | Where-Object { $_.status -eq '0' -and [long]$_.presented -gt 0 }) -or
       ($samples | Where-Object { $_.present_status -ne '0' })){throw 'Invalid DXGI presentation trace'}
    Write-Output "Recorded $($samples.Count) DXGI rows including warm-up"
}
Write-Output "Recorded callback intervals and vertical blank waits in $dir"
