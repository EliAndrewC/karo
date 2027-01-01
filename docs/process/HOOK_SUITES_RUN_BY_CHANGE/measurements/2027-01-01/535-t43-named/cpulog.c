// cpulog.so, preloaded: each process of a command writes its processor nanoseconds at its fork, at each program it becomes and at its end, to $CPULOG
#define _GNU_SOURCE
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include <time.h>
#include <pthread.h>
#include <dlfcn.h>
#include <sys/resource.h>
static char to[512]; static int done;
static void say(char k,int with){
  if(!to[0])return; char b[900],c[600]; int n=0; c[0]=0; struct timespec t,w; struct rusage r;
  clock_gettime(CLOCK_PROCESS_CPUTIME_ID,&t); clock_gettime(CLOCK_REALTIME,&w); getrusage(RUSAGE_CHILDREN,&r);
  if(with){int d=open("/proc/self/cmdline",O_RDONLY|O_CLOEXEC); n=d<0?0:read(d,c,599); if(d>=0)close(d); if(n<0)n=0; for(int i=0;i<n;i++)if((unsigned char)c[i]<32)c[i]=' '; c[n]=0;}
  n=snprintf(b,900,"%ld.%06ld\t%c\t%d\t%d\t%lld\t%lld\t%s\n",w.tv_sec,w.tv_nsec/1000,k,getpid(),getppid(),t.tv_sec*1000000000LL+t.tv_nsec,(r.ru_utime.tv_sec+r.ru_stime.tv_sec)*1000000LL+r.ru_utime.tv_usec+r.ru_stime.tv_usec,c);
  int d=open(to,O_WRONLY|O_APPEND|O_CREAT|O_CLOEXEC,0644); if(d>=0){if(write(d,b,n)){} close(d);}
}
static void child(void){done=0;say('F',0);}
__attribute__((constructor)) static void up(void){char*e=getenv("CPULOG"); if(e&&strlen(e)<511)strcpy(to,e); say('E',1); pthread_atfork(0,0,child);}
__attribute__((destructor)) static void down(void){if(!done){done=1;say('X',0);}}
void _exit(int c){static void(*r)(int); if(!done){done=1;say('X',0);} if(!r)r=dlsym(RTLD_NEXT,"_exit"); r(c); __builtin_unreachable();}
