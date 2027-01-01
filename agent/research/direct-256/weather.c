// Local-only reader. No server, file, firewall, or service changes.
#include <stdio.h>
#include <stdlib.h>
#include "diagnostics.h"

static int show(const uint8_t *data, size_t n) {
    Sample s;
    if (!parse256(data,n,&s)) return 0;
    unsigned h = (unsigned)s.time_of_day;
    printf("tick=%.0f ms  sim=%02u:%02u:%02u  air=%.2f C  road=%.2f C  cloud=%.3f  rain=%.3f  "
           "windRaw=%.2f/%.2f  phaseRaw=%u  timers=%u  rows=%u/%u  bytes=%u\n",
        s.tick_ms,h/3600,h/60%60,h%60,s.air,s.road,s.cloud,s.rain,s.wind,s.direction,
        s.phase_raw,s.timers,s.connections,s.vehicles,(unsigned)n);
    fflush(stdout);
    return 1;
}
#ifdef _WIN32
#include <winsock2.h>
#include <windows.h>
int main(int argc,char **argv) {
    char *end = NULL;
    long port = argc==1 ? 19732 : strtol(argv[1],&end,10);
    if (argc>2 || (end && *end) || port<1024 || port>65535) {
        puts("Usage: Watch-ACC-Weather.exe [1024..65535]"); return 1;
    }
    WSADATA ws;
    if (WSAStartup(MAKEWORD(2,2),&ws)) return 2;
    SOCKET sock=socket(AF_INET,SOCK_DGRAM,IPPROTO_UDP);
    struct sockaddr_in addr={0};
    addr.sin_family=AF_INET; addr.sin_port=htons((unsigned short)port);
    addr.sin_addr.s_addr=htonl(INADDR_LOOPBACK);
    BOOL exclusive=TRUE;
    DWORD timeout=4000;
    if (sock==INVALID_SOCKET ||
        setsockopt(sock,SOL_SOCKET,SO_EXCLUSIVEADDRUSE,(char*)&exclusive,sizeof(exclusive)) ||
        setsockopt(sock,SOL_SOCKET,SO_RCVTIMEO,(char*)&timeout,sizeof(timeout)) ||
        bind(sock,(struct sockaddr*)&addr,sizeof(addr))) {
        printf("Cannot listen on 127.0.0.1:%ld. Windows error %d\n",port,WSAGetLastError());
        return 3;
    }
    printf("ACC 256 diagnostic reader | 127.0.0.1:%ld | Ctrl+C stops the reader\n",port);
    printf("Requires serverDiagnosticsUdpPort=%ld in cfg/configuration.json. No automatic changes.\n",port);
    fflush(stdout);
    uint8_t buf[65536];
    unsigned rejected=0;
    for (;;) {
        struct sockaddr_in src={0}; int len=sizeof(src);
        int n=recvfrom(sock,(char*)buf,sizeof(buf),0,(struct sockaddr*)&src,&len);
        if (n==SOCKET_ERROR) {
            int err=WSAGetLastError();
            if (err!=WSAETIMEDOUT) { printf("Receive error %d\n",err);break; }
            puts("No packet for 4 seconds. Previous readings are stale."); fflush(stdout);
        } else if (src.sin_addr.s_addr!=htonl(INADDR_LOOPBACK) || !show(buf,(size_t)n)) {
            if (++rejected==1 || rejected%100==0) {
                printf("Unsupported or incomplete packet. bytes=%d skipped=%u\n",n,rejected);
                fflush(stdout);
            }
        }
    }
    closesocket(sock); WSACleanup(); return 4;
}
#else
// Offline test harness. One binary packet on stdin.
int main(void) {
    uint8_t data[2049]; size_t n=fread(data,1,sizeof(data),stdin);
    return !show(data,n);
}
#endif
