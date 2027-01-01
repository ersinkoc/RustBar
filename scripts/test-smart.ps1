# The default uses a disposable desktop. Live mode brings temporary windows to the foreground.
param([switch]$Live)
$ErrorActionPreference='Stop'
if(!$Live -and $env:RUSTBAR_PRIVATE_BENCH -ne '1'){throw 'Use measure-isolated.py --mode smart'}
Add-Type -TypeDefinition @"
using System;
using System.Collections.Generic;
using System.Text;
using System.Runtime.InteropServices;
public static class SmartCheck {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int left,top,right,bottom; }
    delegate bool MonitorProc(IntPtr m,IntPtr dc,ref Rect rect,IntPtr data);
    delegate bool WindowProc(IntPtr h,IntPtr data);
    [DllImport("user32.dll")] static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("user32.dll")] static extern bool EnumDisplayMonitors(IntPtr dc,IntPtr clip,MonitorProc proc,IntPtr data);
    [DllImport("user32.dll")] static extern bool EnumWindows(WindowProc f,IntPtr data);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h,out uint pid);
    [DllImport("user32.dll")] static extern int GetWindowTextW(IntPtr h,[MarshalAs(UnmanagedType.LPWStr)] StringBuilder title,int size);
    [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr h,int mode);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool DestroyWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h,uint msg,IntPtr wp,IntPtr lp);
    [DllImport("user32.dll",CharSet=CharSet.Unicode)] static extern IntPtr CreateWindowExW(uint ex,string cls,string title,uint style,int x,int y,int w,int h,IntPtr parent,IntPtr menu,IntPtr instance,IntPtr param);
    public static Rect[] Screens(){
        SetThreadDpiAwarenessContext(new IntPtr(-4));
        var screens = new List<Rect>();
        EnumDisplayMonitors(IntPtr.Zero,IntPtr.Zero,(IntPtr m,IntPtr dc,ref Rect r,IntPtr d)=>{screens.Add(r);return true;},IntPtr.Zero);
        screens.Sort((a,b)=>(a.left==0 && a.top==0?0:1).CompareTo(b.left==0 && b.top==0?0:1));
        return screens.ToArray();
    }
    public static IntPtr Find(uint child,string name){
        IntPtr found=IntPtr.Zero;
        EnumWindows((h,d)=>{
            GetWindowThreadProcessId(h,out uint pid);
            if(pid!=child)return true;
            var text=new StringBuilder(100);GetWindowTextW(h,text,100);
            if(text.ToString()!=name)return true;
            found=h;return false;
        },IntPtr.Zero);
        return found;
    }
    public static IntPtr Cover(Rect r,int trim){
        var h=CreateWindowExW(0x80,"STATIC","RustBar coverage fixture",0x90000004,r.left,r.top,r.right-r.left,r.bottom-r.top-trim,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero);
        if(h==IntPtr.Zero) throw new Exception("Fixture creation failed");
        ShowWindow(h,5);
        SetForegroundWindow(h);
        return h;
    }
}
"@
$exe=Join-Path $PWD 'target/rustbar-visual.exe'
$env:LOCALAPPDATA=Join-Path $env:TEMP ('RustBar-Smart-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force "$env:LOCALAPPDATA/RustBar"|Out-Null
$flags=@('--standalone','--no-downloads','--no-audio','--bottom')
if(!$Live){
$wake="$env:LOCALAPPDATA/wake.log"
$probe=Start-Process $exe -ArgumentList ($flags+'--smart-wake') -WindowStyle Hidden -PassThru -RedirectStandardError $wake
try{
    if(!$probe.WaitForExit(20000) -or $probe.ExitCode){throw 'Wake test failed'}
    $samples=@(Select-String 'Smart wake us=(\d+)' $wake|ForEach-Object {[int]$_.Matches[0].Groups[1].Value})
    if($samples.Count -ne 8){throw 'Missing wake samples'}
    "Injected dock wake to render entry in microseconds: $samples"
}finally{if(!$probe.HasExited){$probe.Kill()}}
}
function Wait-RustBarState([bool]$visible,[bool]$strip){
    for($i=0;$i -lt 100;$i++){
        $extra=[SmartCheck]::Find($child.Id,'RustBar Display')
        if([SmartCheck]::IsWindowVisible($dock) -eq $visible -and [SmartCheck]::IsWindowVisible($extra) -eq $strip){return}
        Start-Sleep -Milliseconds 50
    }
    throw "Expected dock=$visible strip=$strip. Actual dock=$([SmartCheck]::IsWindowVisible($dock)) strip=$([SmartCheck]::IsWindowVisible($extra))"
}
$screens=[SmartCheck]::Screens()
$multiple=$screens.Count -eq 2
foreach($mode in 'dock','taskbar'){
    $opts=$flags
    if(!$Live){$opts+="--smart-fixture"}
    if($multiple){$opts+='--all-displays'}
    if($mode -eq 'taskbar'){$opts+='--taskbar'}
    $child=Start-Process $exe -ArgumentList $opts -PassThru -WindowStyle Hidden -RedirectStandardError "$env:LOCALAPPDATA/$mode.log"
    try{
        Start-Sleep -Seconds 4
        $dock=[SmartCheck]::Find($child.Id,'RustBar')
        if(!$dock){throw 'Dock window missing'}
        Wait-RustBarState $true $multiple
        if(!$Live){
        foreach($code in 7,8){
            [void][SmartCheck]::PostMessageW($dock,689,$code,0)
            Wait-RustBarState ($code -eq 8) ($code -eq 8 -and $multiple)
        }
        "$mode handled simulated lock and unlock"
        }
        foreach($scenario in 'partial','primary','secondary','span'){
            if(!$multiple -and $scenario -in 'secondary','span'){continue}
            $r=$screens[0]
            if($scenario -eq 'secondary'){$r=$screens[1]}
            if($scenario -eq 'span'){
                $r.left=[Math]::Min($r.left,$screens[1].left)
                $r.top=[Math]::Min($r.top,$screens[1].top)
                $r.right=[Math]::Max($r.right,$screens[1].right)
                $r.bottom=[Math]::Max($r.bottom,$screens[1].bottom)
            }
            $h=[SmartCheck]::Cover($r,[int]($scenario -eq 'partial'))
            try{
                Start-Sleep -Milliseconds 450
                if($Live -and [SmartCheck]::GetForegroundWindow() -ne $h){throw 'Foreground not granted'}
                Wait-RustBarState ($scenario -in 'partial','secondary') ($multiple -and $scenario -in 'partial','primary')
                if($Live -and [SmartCheck]::GetForegroundWindow() -ne $h){throw 'Focus changed'}
                "$mode passed $scenario coverage"
                if(!$Live -and $scenario -eq 'primary'){
                    # Exercise our own tray callback, without sending physical input.
                    foreach($open in $true,$false){
                        [void][SmartCheck]::PostMessageW($dock,32979,0,514)
                        Wait-RustBarState $open $multiple
                    }
                    "$mode tray callback opened and dismissed the dashboard"
                }
            }finally{[void][SmartCheck]::DestroyWindow($h)}
            Wait-RustBarState $true $multiple
        }
    }finally{
        if(!$child.HasExited){
            $handle=[SmartCheck]::Find($child.Id,'RustBar')
            if($handle){[void][SmartCheck]::PostMessageW($handle,16,0,0)}
            if(!$child.WaitForExit(5000)){$child.Kill()}
        }
    }
}
