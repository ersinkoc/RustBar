// Separate wall-clock stalls from timer wake-up delays. Windows x64, one group.
// Build with clang++ -std=c++20 -O2 scripts/clock-control.cpp -o target/clock-control.exe
#include <windows.h>
#include <array>
#include <string_view>
#include <vector>
#include <thread>
#include <cstdio>
#include <atomic>
using Stamp = long long;
Stamp now(){ LARGE_INTEGER t; QueryPerformanceCounter(&t); return t.QuadPart; }
constexpr Stamp period=5937500, band=1100000, radius=200000;
constexpr int rounds=16;
struct Row {Stamp start,stop,gap,at;};
struct Probe {unsigned cpu; std::array<Row,rounds*2> rows{};};
// Optional crossover. Only touch this disposable probe and its own unnamed jobs.
int main(int argc, char **argv){
    std::vector<HANDLE> jobs;
    if(argc>2)return 4;
    if(argc==2){
        const bool self=std::string_view(argv[1])=="self";
        const bool capped=std::string_view(argv[1])=="capped";
        if(!self && !capped && std::string_view(argv[1])!="plain")return 4;
        for(int i=0;i<8;i++){
            HANDLE job=CreateJobObjectW(nullptr,nullptr);
            if(!job)return 5;
            jobs.push_back(job);
            if(capped || (self && i==0)){
                JOBOBJECT_CPU_RATE_CONTROL_INFORMATION rate{};
                rate.ControlFlags=JOB_OBJECT_CPU_RATE_CONTROL_ENABLE|JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP;
                rate.CpuRate=10000;
                if(!SetInformationJobObject(job,JobObjectCpuRateControlInformation,&rate,sizeof(rate)))return 6;
                JOBOBJECT_CPU_RATE_CONTROL_INFORMATION read{};
                if(!QueryInformationJobObject(job,JobObjectCpuRateControlInformation,&read,sizeof(read),nullptr)
                    || read.CpuRate!=rate.CpuRate || read.ControlFlags!=rate.ControlFlags)return 7;
            }
        }
        if(self && !AssignProcessToJobObject(jobs.front(),GetCurrentProcess()))return 8;
    }
    LARGE_INTEGER freq; QueryPerformanceFrequency(&freq);
    DWORD_PTR mask=0,system=0;
    if(freq.QuadPart!=10000000 || !GetProcessAffinityMask(GetCurrentProcess(),&mask,&system))return 1;
    std::vector<Probe> probes;
    for(unsigned i=0;i<64;i+=2)if(mask&(1ull<<i)) probes.push_back(Probe{i});
    if(probes.size()<2)return 2;
    std::atomic<bool> failed=false;
    std::vector<std::thread> threads;
    const auto base=(now()/period+2)*period+band;
    for(auto &probe:probes)threads.emplace_back([&probe,&failed,base]{
        if(!SetThreadAffinityMask(GetCurrentThread(),1ull<<probe.cpu)){fprintf(stderr,"Affinity %lu\n",GetLastError());failed=true;return;}
        HANDLE timer=CreateWaitableTimerExW(nullptr,nullptr,2,TIMER_MODIFY_STATE|SYNCHRONIZE);
        if(!timer){failed=true;return;}
        for(int i=0;i<rounds*2;++i){
            const auto center=base+period*i/2;
            auto &r=probe.rows[i];
            LARGE_INTEGER due; due.QuadPart=now()-(center-radius);
            if(due.QuadPart>=0){r.start=r.stop=now();continue;}
            if(!SetWaitableTimer(timer,&due,0,nullptr,nullptr,FALSE)){
                fprintf(stderr,"Timer setup failed %lu\n",GetLastError());failed=true;break;
            }
            // Initial alignment can take 2 periods plus the phase offset.
            const auto result=WaitForSingleObject(timer,2000);
            if(result!=WAIT_OBJECT_0){
                fprintf(stderr,"Wait %lu on %u at %d, relative delay %lld, end %lld\n",result,probe.cpu,i,due.QuadPart,now()-center);failed=true;break;
            }
            Stamp prev=r.start=now();
            while(prev<center+radius){
                YieldProcessor();
                Stamp t=now();
                if(t-prev>r.gap){r.gap=t-prev;r.at=t;}
                prev=t;
            }
            r.stop=prev;
        }
        CloseHandle(timer);
    });
    for(auto &t:threads)t.join();
    if(failed)return 3;
    puts("cpu,round,window,start,stop,max_gap,end_of_gap");
    for(const auto &p:probes)for(int i=0;i<rounds*2;++i){
        auto r=p.rows[i];
        printf("%u,%d,%s,%lld,%lld,%lld,%lld\n",p.cpu,i/2,i%2?"control":"predicted",r.start,r.stop,r.gap,r.at);
    }
    for(auto job:jobs)CloseHandle(job);
}
