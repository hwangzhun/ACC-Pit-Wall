// Synthetic A/B test. Only launches this program's own writer.
// The console comparison uses a private screen buffer and never scrapes the user's window.
#define _WIN32_WINNT 0x0A00
#define NTDDI_VERSION 0x0A000006
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include <stdarg.h>
#include <stdlib.h>

typedef int (__cdecl *vf_t)(unsigned long long,void*,const char*,void*,va_list);
typedef void* (__cdecl *io_t)(unsigned);
static vf_t vf;
static io_t io;
static void sample(const char *fmt,...) {
 va_list args; va_start(args,fmt); vf(0,io(1),fmt,NULL,args); va_end(args);
}
static int emit(void) {
 HMODULE crt=LoadLibraryExW(L"ucrtbase.dll",NULL,LOAD_LIBRARY_SEARCH_SYSTEM32);
 if(!crt) return 2;
 vf=(vf_t)GetProcAddress(crt,"__stdio_common_vfprintf");
 io=(io_t)GetProcAddress(crt,"__acrt_iob_func");
 if(!vf||!io) return 3;
 DWORD mode=0; int console=GetConsoleMode(GetStdHandle(STD_OUTPUT_HANDLE),&mode);
 sample("ConsoleMode=%d\n",console);
 for(int i=0;i<3;i++){
  Sleep(600);
  sample("CarID 1001 : new split on sector %d (%d)\n",i,i==0?38280:i==1?42320:40092);
 }
 Sleep(600); sample("CarID 1001 : lap closed (%d)\n",120692);
 Sleep(1200);
 return 0;
}
static int compare(int screen) {
    SECURITY_ATTRIBUTES sa = {sizeof(sa),NULL,TRUE};
    HANDLE reader=NULL,writer=NULL;
    if (screen) {
        reader=CreateConsoleScreenBuffer(GENERIC_READ|GENERIC_WRITE,
            FILE_SHARE_READ|FILE_SHARE_WRITE,&sa,CONSOLE_TEXTMODE_BUFFER,NULL);
        if(reader==INVALID_HANDLE_VALUE) return 1;
        writer=reader;
    } else {
        if(!CreatePipe(&reader,&writer,&sa,0))return 1;
        if(!SetHandleInformation(reader,HANDLE_FLAG_INHERIT,0))return 1;
    }
    STARTUPINFOW si={0}; PROCESS_INFORMATION pi={0};
    si.cb=sizeof(si);si.dwFlags=STARTF_USESTDHANDLES;
    si.hStdInput=CreateFileW(L"NUL",GENERIC_READ,FILE_SHARE_READ|FILE_SHARE_WRITE,&sa,OPEN_EXISTING,0,NULL);
    si.hStdOutput=writer;si.hStdError=writer;
    WCHAR cmd[]=L"console-test.exe --emit",self[MAX_PATH];
    DWORD n=GetModuleFileNameW(NULL,self,MAX_PATH);
    if(!n||n>=MAX_PATH)return 1;
    ULONGLONG start=GetTickCount64();
    if(!CreateProcessW(self,cmd,NULL,NULL,TRUE,0,NULL,NULL,&si,&pi))return 1;
    CloseHandle(si.hStdInput);
    if(!screen)CloseHandle(writer);
    char data[4096]={0}; DWORD used=0;
    const char *tags[]={"ConsoleMode=","sector 0","sector 1","sector 2","lap closed"};
    int shown[5]={0};
    for(int end=0;end<3 && GetTickCount64()-start<8000;){
        DWORD avail=0,count=0;
        if(screen) {
            if(!ReadConsoleOutputCharacterA(reader,data,sizeof(data)-1,(COORD){0,0},&used))break;
        } else if(PeekNamedPipe(reader,NULL,0,NULL,&avail,NULL)&&avail&&used<sizeof(data)-1) {
            if(!ReadFile(reader,data+used,min(avail,sizeof(data)-used-1),&count,NULL))break;
            used+=count;
        }
        data[used]=0;
        for(int i=0;i<5;i++)if(!shown[i]){
            char *f=strstr(data,tags[i]);
            if(f){
                shown[i]=1;
                printf("%-7s %5llu ms  %s%c\n",screen?"console":"pipe",
                    GetTickCount64()-start,tags[i],i==0?f[strlen(tags[i])]:' ');
                fflush(stdout);
            }
        }
        if(WaitForSingleObject(pi.hProcess,10)==WAIT_OBJECT_0){end++;Sleep(10);}
    }
    CloseHandle(reader);CloseHandle(pi.hThread);CloseHandle(pi.hProcess);
    return !(shown[0]&&shown[1]&&shown[2]&&shown[3]&&shown[4]);
}
int main(int argc,char**argv) {
    if(argc==2&&!strcmp(argv[1],"--emit"))return emit();
    puts("Synthetic UCRT test. No ACC or network access. Scheduled at 600, 1200, 1800, 2400 ms. Exit at 3600 ms.");
    if(compare(0)||compare(1)){
        printf("Incomplete test. Run in a Windows console. Win32 status=%lu\n",GetLastError());
        return 1;
    }
    return 0;
}
