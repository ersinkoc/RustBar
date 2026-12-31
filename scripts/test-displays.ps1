# Run on a disposable Win32 desktop with the real connected monitors.
param([switch]$MissingDisplay)
$ErrorActionPreference='Stop'
if ($env:RUSTBAR_PRIVATE_BENCH -ne '1'){throw 'Use python scripts/measure-isolated.py --mode displays'}
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;
public static class DisplayCheck {
    public static string Evidence="";
    [DllImport("user32.dll")] static extern bool PostMessageW(IntPtr h,uint msg,IntPtr wp,IntPtr lp);
    public static void CloseDock(uint pid){
        EnumWindows((h,d)=>{
            uint owner; GetWindowThreadProcessId(h,out owner);
            if(owner!=pid)return true;
            var title=new StringBuilder(128);GetWindowTextW(h,title,128);
            if(title.ToString()=="RustBar") PostMessageW(h,16,IntPtr.Zero,IntPtr.Zero);
            return true;
        },IntPtr.Zero);
    }
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left,Top,Right,Bottom; }
    [StructLayout(LayoutKind.Sequential)] struct Info { public int Size; public Rect Full, Work; public uint Flags; }
    [StructLayout(LayoutKind.Sequential)] struct Point {public int X,Y;}
    delegate bool MonitorProc(IntPtr m,IntPtr dc,IntPtr bounds,IntPtr data);
    delegate bool WindowProc(IntPtr h,IntPtr data);
    [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] static extern bool EnumDisplayMonitors(IntPtr dc,IntPtr clip,MonitorProc proc,IntPtr data);
    [DllImport("user32.dll")] static extern bool GetMonitorInfoW(IntPtr m,ref Info info);
    [DllImport("user32.dll")] static extern bool EnumWindows(WindowProc f,IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
    [DllImport("user32.dll")] static extern int GetWindowTextW(IntPtr h,[MarshalAs(UnmanagedType.LPWStr)] StringBuilder title,int size);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern uint GetDpiForWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool GetClientRect(IntPtr h,out Rect r);
    [DllImport("user32.dll")] static extern bool ClientToScreen(IntPtr h,ref Point p);
    public static int Check(uint pid,int main,bool top,bool report,bool missing){
        IntPtr old=SetThreadDpiAwarenessContext(new IntPtr(-4));
        try {
            Evidence="";
            var screens=new List<Info>();
            EnumDisplayMonitors(IntPtr.Zero,IntPtr.Zero,(m,dc,b,d)=>{
                Info data=new Info{Size=Marshal.SizeOf<Info>()};
                if(GetMonitorInfoW(m,ref data)) screens.Add(data);
                return true;
            },IntPtr.Zero);
            screens.Sort((a,b)=>a.Flags!=b.Flags ? b.Flags.CompareTo(a.Flags) :
                a.Work.Left!=b.Work.Left ? a.Work.Left.CompareTo(b.Work.Left) : a.Work.Top.CompareTo(b.Work.Top));
            var windows=new List<IntPtr>();
            EnumWindows((h,d)=>{uint p;GetWindowThreadProcessId(h,out p);if(p==pid && IsWindowVisible(h))windows.Add(h);return true;},IntPtr.Zero);
            var seen=new HashSet<int>();
            foreach(var h in windows){
                var caption=new StringBuilder(128);GetWindowTextW(h,caption,128);
                var title=caption.ToString();
                if(title!="RustBar" && title!="RustBar Display")continue;
                Rect size;Point start=new Point();
                if(!GetClientRect(h,out size)||!ClientToScreen(h,ref start))throw new Exception("Missing client bounds");
                int x=start.X,y=start.Y,w=size.Right,height=size.Bottom;
                int index=screens.FindIndex(s=>x>=s.Work.Left && y>=s.Work.Top && x+w<=s.Work.Right && y+height<=s.Work.Bottom);
                var dpi=GetDpiForWindow(h);
                if(report) Evidence+=String.Format("Monitor {0}, {1}, {2} DPI, client ({3},{4}) {5}x{6}\n",index,title,dpi,x,y,w,height);
                if(index<0||!seen.Add(index)) throw new Exception("Off-screen or duplicate strip");
                if((index==main)!=(title=="RustBar"))throw new Exception("Wrong primary dock assignment");
                var area=screens[index].Work;
                var inset=top ? y-area.Top : area.Bottom-y-height;
                var room = area.Bottom-area.Top >= Math.Ceiling(492*dpi/96.0)+20;
                var logicalHeight = index==main ? (room ? 492 : 68) : 50;
                if(Math.Abs(inset-(index==main?10:8))>2 || Math.Abs(x*2+w-area.Left-area.Right)>3 ||
                   Math.Abs(height-logicalHeight*dpi/96.0)>2) throw new Exception("Unexpected strip alignment or DPI");
            }
            if(seen.Count!=screens.Count || (missing ? screens.Count!=1 : screens.Count<2))throw new Exception("Unexpected monitor count or missing dock");
            return screens.Count;
        } finally {SetThreadDpiAwarenessContext(old);}
    }
}
"@
$root=Split-Path $PSScriptRoot -Parent
$version=& "$PSScriptRoot/version.ps1"
$exe=Join-Path $root "target/RustBar-$version-windows-x64/rustbar.exe"
$profileRoot=Join-Path $env:TEMP ("RustBar-Displays-"+[guid]::NewGuid().ToString('N'))
$count=if($MissingDisplay){1}else{2}
for($main=0;$main -lt $count;$main++){
    foreach($edge in 'top','bottom'){
        $env:LOCALAPPDATA=Join-Path $profileRoot "$main-$edge"
        New-Item -ItemType Directory -Force "$env:LOCALAPPDATA/RustBar"|Out-Null
        $requested=if($MissingDisplay){1}else{$main}
        @{language=0;screen=$requested;all_displays=$true;motion=$false}|ConvertTo-Json|Set-Content "$env:LOCALAPPDATA/RustBar/settings.json"
        $child=Start-Process $exe -ArgumentList '--standalone','--no-downloads','--no-audio','--show-dock',"--$edge" -PassThru -WindowStyle Hidden -RedirectStandardError "$env:LOCALAPPDATA/app.log"
        try{
            Start-Sleep -Seconds 4
            foreach($sample in 1..3){
                if($child.HasExited){throw "Early exit. See $env:LOCALAPPDATA/app.log"}
                $count=[DisplayCheck]::Check($child.Id,$main,($edge -eq 'top'),($sample -eq 1),$MissingDisplay.IsPresent)
                if($sample -eq 1){[DisplayCheck]::Evidence.Trim()}
                Start-Sleep -Milliseconds 1100
            }
            "Passed $edge edge on monitor $main (requested $requested) across $count displays"
        }finally{
            if(!$child.HasExited){
                [DisplayCheck]::CloseDock($child.Id)
                if(!$child.WaitForExit(6000)){$child.Kill();throw 'Failed to close test window'}
            }
            if($child.ExitCode){throw 'Test dock exited with an error'}
        }
    }
}
