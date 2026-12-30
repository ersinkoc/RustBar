// Diagnostic companion for --bench-native --output-marker at 100% DPI.
// Only a 96 x 24 pixel marker is read back. No images or pixel values are saved.
#include <d3d11.h>
#include <dxgi1_2.h>
#include <wrl/client.h>
#include <cstdio>
#include <vector>
#include <cstdint>
using Microsoft::WRL::ComPtr;
#pragma comment(lib,"d3d11.lib")
#pragma comment(lib,"dxgi.lib")
#pragma comment(lib,"user32.lib")
#define CHECK(expr) do { HRESULT hr=(expr); if(FAILED(hr)){fprintf(stderr,"Line %d: %08lx\n",__LINE__,hr);return 1;} } while(0)

struct Sample { long long stamp; UINT accumulated; unsigned id; };
int wmain(int argc, wchar_t **argv) {
    if(argc!=5)return 2;
    SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    DWORD pid=wcstoul(argv[1],nullptr,10);
    HWND window=reinterpret_cast<HWND>(_wcstoui64(argv[2],nullptr,10));
    ComPtr<IDXGIFactory1> factory;
    CHECK(CreateDXGIFactory1(IID_PPV_ARGS(&factory)));
    ComPtr<IDXGIAdapter1> adapter;
    ComPtr<IDXGIOutput> output;
    DXGI_OUTPUT_DESC display{};
    bool found=false;
    for(UINT i=0;!found && factory->EnumAdapters1(i,adapter.ReleaseAndGetAddressOf())==S_OK;++i){
        for(UINT j=0;adapter->EnumOutputs(j,output.ReleaseAndGetAddressOf())==S_OK;++j){
            CHECK(output->GetDesc(&display));
            if(!wcscmp(display.DeviceName,argv[3]) && display.AttachedToDesktop){found=true;break;}
        }
    }
    if(!found || display.Rotation!=DXGI_MODE_ROTATION_IDENTITY)return 3;
    ComPtr<ID3D11Device> device;
    ComPtr<ID3D11DeviceContext> context;
    CHECK(D3D11CreateDevice(adapter.Get(),D3D_DRIVER_TYPE_UNKNOWN,nullptr,0,nullptr,0,
                            D3D11_SDK_VERSION,&device,nullptr,&context));
    ComPtr<IDXGIOutput1> out;
    CHECK(output.As(&out));
    ComPtr<IDXGIOutputDuplication> copy;
    CHECK(out->DuplicateOutput(device.Get(),&copy));
    D3D11_TEXTURE2D_DESC desc{};
    desc.Width=96;desc.Height=24;desc.ArraySize=desc.MipLevels=desc.SampleDesc.Count=1;
    desc.Format=DXGI_FORMAT_B8G8R8A8_UNORM;
    desc.Usage=D3D11_USAGE_STAGING;desc.CPUAccessFlags=D3D11_CPU_ACCESS_READ;
    // Never stall acquisition on an incomplete GPU copy. Reading these
    // small tiles in order also makes backlog visible instead of dropping IDs.
    constexpr unsigned depth=32;
    unsigned deferred=0,highWater=0;
    SetThreadPriority(GetCurrentThread(),THREAD_PRIORITY_ABOVE_NORMAL);
    ComPtr<ID3D11Texture2D> staging[depth];
    for(auto& texture:staging)CHECK(device->CreateTexture2D(&desc,nullptr,&texture));
    Sample pending[depth]{};
    unsigned issued=0,drained=0;
    std::vector<Sample> samples;
    samples.reserve(2500);
    auto decode=[&](unsigned index,bool wait)->HRESULT{
        D3D11_MAPPED_SUBRESOURCE map{};
        const auto result=context->Map(staging[index].Get(),0,D3D11_MAP_READ,
            wait?0:D3D11_MAP_FLAG_DO_NOT_WAIT,&map);
        if(FAILED(result))return result;
        unsigned id=0;
        for(unsigned line=0;line<24 && !id;++line){
            auto pixels=static_cast<uint8_t*>(map.pData)+line*map.RowPitch;
            for(unsigned channel=0;channel<3 && !id;++channel){
                uint32_t bits=0;
                for(unsigned bit=0;bit<32;bit++)
                    bits|=uint32_t(pixels[(bit*3+channel)*4+1]>128)<<bit;
                if((bits&0xf000)==0xa000 && uint16_t(bits>>16)==uint16_t(~bits))
                    id=bits&4095u;
            }
        }
        context->Unmap(staging[index].Get(),0);
        pending[index].id=id;
        samples.push_back(pending[index]);
        return S_OK;
    };
    auto until=GetTickCount64()+20000;
    while(GetTickCount64()<until){
        DWORD owner=0;
        GetWindowThreadProcessId(window,&owner);
        if(owner!=pid)break;
        DXGI_OUTDUPL_FRAME_INFO info{};
        ComPtr<IDXGIResource> frame;
        auto acquired=copy->AcquireNextFrame(80,&info,&frame);
        if(acquired==DXGI_ERROR_WAIT_TIMEOUT)continue;
        CHECK(acquired);
        if(info.LastPresentTime.QuadPart){
            RECT client{};
            POINT point{};
            if(!GetClientRect(window,&client)||!ClientToScreen(window,&point))break;
            if(client.right!=1080 || GetDpiForWindow(window)!=96)return 4;
            int x=point.x+492-display.DesktopCoordinates.left;
            int y=point.y+client.bottom-46-display.DesktopCoordinates.top;
            if(x<0||y<0||x+96>display.DesktopCoordinates.right-display.DesktopCoordinates.left||
               y+24>display.DesktopCoordinates.bottom-display.DesktopCoordinates.top)return 5;
            ComPtr<ID3D11Texture2D> surface;
            CHECK(frame.As(&surface));
            D3D11_BOX region{UINT(x),UINT(y),0,UINT(x+96),UINT(y+24),1};
            unsigned slot=issued%depth;
            context->CopySubresourceRegion(staging[slot].Get(),0,0,0,0,surface.Get(),0,&region);
            context->Flush();
            pending[slot]={info.LastPresentTime.QuadPart,info.AccumulatedFrames,0};
            ++issued;
            if(issued-drained>highWater)highWater=issued-drained;
        }
        CHECK(copy->ReleaseFrame());
        while(issued-drained>2){
            const auto mapped=decode(drained%depth,false);
            if(mapped==DXGI_ERROR_WAS_STILL_DRAWING){++deferred;break;}
            CHECK(mapped);
            ++drained;
        }
        if(issued-drained==depth){fprintf(stderr,"Readback queue full\n");return 8;}
    }
    while(drained<issued){
        CHECK(decode(drained%depth,true));
        ++drained;
    }
    fprintf(stderr,"Queued samples: %u, peak depth: %u, deferred maps: %u\n",issued,highWater,deferred);
    FILE* f=nullptr;
    if(_wfopen_s(&f,argv[4],L"wb")||!f)return 6;
    fprintf(f,"qpc,accumulated,id\n");
    for(auto row:samples)fprintf(f,"%lld,%u,%u\n",row.stamp,row.accumulated,row.id);
    return fclose(f)!=0 || samples.empty();
}
