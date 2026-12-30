# Windows-only control measurement. No RustBar process, display changes or screen capture.
param([string]$OutputPath='target/clock-floor.json')
$ErrorActionPreference='Stop'
if(Get-Process rustbar* -ErrorAction SilentlyContinue){throw 'Close RustBar before the independent clock test'}
Add-Type -TypeDefinition @"
using System;
using System.Diagnostics;
using System.Runtime.InteropServices;
public static class TimerControl {
    [DllImport("kernel32.dll",CharSet=CharSet.Unicode)] static extern IntPtr CreateWaitableTimerExW(IntPtr a,string n,uint flags,uint access);
    [DllImport("kernel32.dll")] static extern bool SetWaitableTimer(IntPtr h,ref long time,int period,IntPtr callback,IntPtr arg,bool resume);
    [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr h,uint ms);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    public static long[] Capture(){
        var h=CreateWaitableTimerExW(IntPtr.Zero,null,2,0x100002);
        if(h==IntPtr.Zero) throw new Exception("High resolution timer unavailable");
        try{
            var data=new long[12000];
            int i=0;
            long stop=Stopwatch.GetTimestamp()+Stopwatch.Frequency*12;
            do{
                long due=-20000;
                if(!SetWaitableTimer(h,ref due,0,IntPtr.Zero,IntPtr.Zero,false)||WaitForSingleObject(h,1000)!=0)
                    throw new Exception("Timer wait failed");
                data[i++]=Stopwatch.GetTimestamp();
            }while(data[i-1]<stop && i<data.Length);
            Array.Resize(ref data,i);
            return data;
        }finally{CloseHandle(h);}
    }
}
"@
$times=[TimerControl]::Capture()
if(Get-Process rustbar* -ErrorAction SilentlyContinue){throw 'RustBar started during the control run'}
@{frequency=[Diagnostics.Stopwatch]::Frequency;target_us=2000;ticks=$times}|ConvertTo-Json -Compress|Set-Content -Encoding utf8NoBOM -LiteralPath $OutputPath
"Recorded $($times.Length) timer completions without RustBar"
