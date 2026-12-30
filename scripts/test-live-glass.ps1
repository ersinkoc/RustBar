# Attended test on the input desktop. Only fixture pixels are sampled.
param([string]$Binary='target/release/rustbar.exe')
$ErrorActionPreference='Stop'
if(Get-Process rustbar,rustbar-visual -ErrorAction SilentlyContinue){throw 'Use a desktop without another RustBar instance'}
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class LiveGlass {
    [StructLayout(LayoutKind.Sequential)] public struct Point {public int x,y;}
    [StructLayout(LayoutKind.Sequential)] public struct Rect {public int left,top,right,bottom;}
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindow(string cls,string title);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr h,out Rect r);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h,ref Point p);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h,out Rect r);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h,IntPtr after,int x,int y,int w,int height,uint flags);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Point p);
    [DllImport("user32.dll")] static extern IntPtr GetDC(IntPtr h);
    [DllImport("user32.dll")] static extern int ReleaseDC(IntPtr h,IntPtr dc);
    [DllImport("gdi32.dll")] static extern uint GetPixel(IntPtr dc,int x,int y);
    [DllImport("dwmapi.dll")] public static extern int DwmFlush();
    public static Rect Bounds(IntPtr h,bool client){
        Rect r; Point p=new Point();
        if(client){
            if(!GetClientRect(h,out r)||!ClientToScreen(h,ref p))throw new Exception("Client unavailable");
            r.left=p.x;r.top=p.y;r.right+=p.x;r.bottom+=p.y;
        }else if(!GetWindowRect(h,out r))throw new Exception("Taskbar unavailable");
        return r;
    }
    public static int Sample(IntPtr owner,int x,int y){
        if(WindowFromPoint(new Point{x=x,y=y})!=owner)throw new Exception("Unexpected hit target at "+x+","+y);
        var dc=GetDC(IntPtr.Zero);
        try{
            uint c=GetPixel(dc,x,y);
            if(c==0xffffffff)throw new Exception("Read failed");
            return (int)(((c&255)<<16)|(c&65280)|((c>>16)&255));
        } finally {ReleaseDC(IntPtr.Zero,dc);}
    }
}
"@
$old=[LiveGlass]::SetThreadDpiAwarenessContext([IntPtr](-4))
$profileBefore=$env:LOCALAPPDATA
$child=$null
$patches=@()
try {
    $shell=[LiveGlass]::FindWindow('Shell_TrayWnd',$null)
    $r=[LiveGlass]::Bounds($shell,$false)
    $width=$r.right-$r.left
    if($width -lt 1800 -or $r.bottom-$r.top -lt 40){throw 'Requires a wide primary display with a visible bottom taskbar'}
    $xs=@(($r.left+220),($r.right-220))
    foreach($x in $xs){
        $box=[Windows.Forms.Form]::new()
        $patches+=$box
        $box.FormBorderStyle='None'
        $box.ShowInTaskbar=$false
        $box.StartPosition='Manual'
        $box.BackColor=[Drawing.Color]::FromArgb(30,124,145)
        if(![LiveGlass]::SetWindowPos($box.Handle,[IntPtr](-1),($x-50),($r.top-140),100,($r.bottom-$r.top+140),0x50)){throw 'Cannot place swatch'}
    }
    [Windows.Forms.Application]::DoEvents()
    foreach($i in 0,1){
        $box=$patches[$i]
        $box.TopMost=$true
        if(![LiveGlass]::SetWindowPos($box.Handle,[IntPtr](-1),($xs[$i]-50),($r.top-140),100,($r.bottom-$r.top+160),0x50)){throw 'Cannot raise swatch'}
        $box.Refresh()
    }
    [Windows.Forms.Application]::DoEvents()
    Start-Sleep -Milliseconds 180
    [void][LiveGlass]::DwmFlush()
    foreach($i in 0,1){
        $sample=[LiveGlass]::Sample($patches[$i].Handle,$xs[$i],($r.bottom-2))
        if($sample -ne 0x1e7c91){throw 'Missing backing swatch over Explorer'}
    }
    $env:LOCALAPPDATA=Join-Path $env:TEMP ("RustBar-Glass-"+[guid]::NewGuid().ToString('N'))
    New-Item -ItemType Directory -Force "$env:LOCALAPPDATA/RustBar"|Out-Null
    @{language=0;motion=$false;material=0}|ConvertTo-Json|Set-Content "$env:LOCALAPPDATA/RustBar/settings.json"
    $child=Start-Process $Binary -WindowStyle Hidden -ArgumentList '--standalone','--no-downloads','--no-audio','--taskbar','--panel' -PassThru
    for($i=0;$i -lt 60;$i++){[Windows.Forms.Application]::DoEvents();Start-Sleep -Milliseconds 50}
    $child.Refresh()
    $h=$child.MainWindowHandle
    $bar=[LiveGlass]::Bounds($h,$true)
    if($bar.left -ne $r.left -or $bar.right -ne $r.right -or $bar.bottom -ne $r.bottom -or $bar.top -ge $r.top-200){throw 'The expanded window does not cover the native taskbar'}
    $baseline=@()
    foreach($color in [Drawing.Color]::FromArgb(30,124,145),[Drawing.Color]::FromArgb(166,70,111)){
        foreach($box in $patches){$box.BackColor=$color;$box.Refresh()}
        [Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 240
        [void][LiveGlass]::DwmFlush()
        $samples=@()
        foreach($i in 0,1){
            $x=$xs[$i]
            $seen=[LiveGlass]::Sample($patches[$i].Handle,$x,($r.top-75))
            if($seen -ne ($color.ToArgb() -band 0xffffff)){throw "Swatch mismatch on side $i ($seen)"}
            foreach($y in $r.top,($r.top+2),($r.bottom-2),($r.bottom-1)){
                $samples+=[LiveGlass]::Sample($h,$x,$y)
            }
        }
        foreach($x in $r.left,($r.right-1)){
            foreach($y in $r.top,($r.bottom-1)){[void][LiveGlass]::Sample($h,$x,$y)}
        }
        [void][LiveGlass]::Sample($h,($r.left+[int]($width/2)),($r.top-75))
        if($baseline.Count -and ($baseline -join ',') -ne ($samples -join ',')){throw 'Backdrop color leaked into taskbar'}
        $baseline=$samples
        "Verified both wing colors and hit targets, dashboard center and all taskbar corners for $($color.Name)"
    }
    "Verified $width x $($r.bottom-$r.top) shell coverage and $($baseline.Count) unchanged strip samples"
} catch {
    Write-Warning $_.Exception.Message
    throw
} finally {
    foreach($box in $patches){$box.Dispose()}
    $env:LOCALAPPDATA=$profileBefore
    [void][LiveGlass]::SetThreadDpiAwarenessContext($old)
    if($child -and !$child.HasExited){
        [void]$child.CloseMainWindow()
        if(!$child.WaitForExit(7000)){$child.Kill();throw 'Test window shutdown timeout'}
    }
}
