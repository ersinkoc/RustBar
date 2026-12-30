// Separate wall-clock stalls from timer wake-up delays. Windows x64, one group.
// Build with clang++ -std=c++20 -O2 scripts/clock-control.cpp -o target/clock-control.exe
#include <windows.h>
#include <array>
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
int main(){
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
        if(!SetThreadAffinityMask(GetCurrentThread(),1ull<<probe.cpu)){failed=true;return;}
        HANDLE timer=CreateWaitableTimerExW(nullptr,nullptr,2,TIMER_MODIFY_STATE|SYNCHRONIZE);
        if(!timer){failed=true;return;}
        for(int i=0;i<rounds*2;++i){
            const auto center=base+period*i/2;
            auto &r=probe.rows[i];
            LARGE_INTEGER due; due.QuadPart=now()-(center-radius);
            if(due.QuadPart>=0 || !SetWaitableTimer(timer,&due,0,nullptr,nullptr,FALSE)
                || WaitForSingleObject(timer,1000)!=WAIT_OBJECT_0){failed=true;break;}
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
}