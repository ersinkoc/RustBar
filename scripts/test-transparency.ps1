# Run inside the disposable Win32 desktop provided by measure-isolated.py.
$ErrorActionPreference='Stop'
if ($env:RUSTBAR_PRIVATE_BENCH -ne '1') {throw 'Use the private desktop runner'}
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class RegionCheck {
    [StructLayout(LayoutKind.Sequential)] struct Rect { public int Left,Top,Right,Bottom; }
    [StructLayout(LayoutKind.Sequential)] struct Point {public int X,Y;}
    [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr window);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window,out Rect bounds);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr window,out Rect bounds);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr window,ref Point point);
    [DllImport("user32.dll")] static extern int GetWindowRgn(IntPtr window,IntPtr region);
    [DllImport("gdi32.dll")] static extern IntPtr CreateRectRgn(int x,int y,int right,int bottom);
    [DllImport("gdi32.dll")] static extern bool PtInRegion(IntPtr region,int x,int y);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr handle);

    public static void Verify(IntPtr window,bool top,bool wide,bool taskbar=false,bool open=false,bool parked=false) {
        IntPtr old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        IntPtr region=CreateRectRgn(0,0,0,0);
        try {
            Rect outer,client;
            Point origin=new Point();
            if(GetWindowRgn(window,region)==0 || !GetWindowRect(window,out outer) ||
               !GetClientRect(window,out client) || !ClientToScreen(window,ref origin))
                throw new Exception("Cannot read the dock region");
            double scale=GetDpiForWindow(window)/96.0;
            int width=(int)Math.Round(client.Right/scale);

            Action<int,int,bool> check=(x,y,inside)=>{
                int px=origin.X-outer.Left+(int)Math.Round(x*scale);
                int py=origin.Y-outer.Top+(int)Math.Round((top ? y : 492-y)*scale);
                if(PtInRegion(region,px,py)!=inside)
                    throw new Exception("Unexpected native region at "+x+","+y);
            };
            if(taskbar) {
                int height=open?634:52;
                if(width<=1250 || Math.Abs(client.Bottom/scale-height)>2) throw new Exception("Unexpected taskbar bounds");
                check(24,height-26,true);
                check(width-24,height-26,true);
                check(0,0,!open);check(0,height-1,true);check(width-1,height-1,true);
                if(open){
                    check(width/2,240,true);
                    check(width/2-620,240,false);
                    check(width/2+620,240,false);
                }
                return;
            }
            if(width<850 || Math.Abs(client.Bottom/scale-492)>2)throw new Exception("Expected a split dock and open Island");
            check(50,34,true);check(width/2,34,true);check(width-50,34,true);
            check(252,34,false);check(width-304,34,false);
            check(width/2,72,false);check(width/2,160,!parked);
            check(4,160,false);check(width-4,160,false);
            check(width/2,410,wide);check(width/2+332,160,wide);
        } finally {DeleteObject(region);SetThreadDpiAwarenessContext(old);}
    }
}
"@
$root=Split-Path $PSScriptRoot -Parent
$version=& "$PSScriptRoot/version.ps1"
$exe=Join-Path $root "target/RustBar-$version-windows-x64/rustbar.exe"
$env:LOCALAPPDATA=Join-Path $env:TEMP ("RustBar-Region-"+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA/RustBar"|Out-Null
foreach($edge in 'bottom','top'){
    foreach($size in 'show-dock','island-live','island-wide'){
        $child=Start-Process $exe -ArgumentList '--standalone','--no-downloads','--no-audio','--show-dock',"--$edge","--$size" -PassThru -WindowStyle Hidden
        try{
            Start-Sleep -Seconds 3
            $child.Refresh()
            if($child.HasExited -or !$child.MainWindowHandle){throw 'Missing dock'}
            [RegionCheck]::Verify($child.MainWindowHandle,($edge -eq 'top'),($size -eq 'island-wide'),$false,$false,($size -eq 'show-dock'))
            "Passed native hit regions for $edge $size"
        }finally{
            if(!$child.HasExited){
                [void]$child.CloseMainWindow()
                if(!$child.WaitForExit(6000)){$child.Kill();throw 'Shutdown timeout'}
            }
        }
    }
}

foreach($open in $true,$false){
    $flags=@('--standalone','--no-downloads','--no-audio','--taskbar')
    if($open){$flags+='--panel'}else{$flags+='--show-dock'}
    $child=Start-Process $exe -ArgumentList $flags -PassThru -WindowStyle Hidden
    try {
        Start-Sleep -Seconds 3
        $child.Refresh()
        if($child.HasExited -or !$child.MainWindowHandle){throw 'Missing taskbar'}
        [RegionCheck]::Verify($child.MainWindowHandle,$true,$false,$true,$open,$false)
        "Passed native taskbar hit regions with dashboard open=$open"
    } finally {
        if(!$child.HasExited){
            [void]$child.CloseMainWindow()
            if(!$child.WaitForExit(6000)){$child.Kill();throw 'Shutdown timeout'}
        }
    }
}
