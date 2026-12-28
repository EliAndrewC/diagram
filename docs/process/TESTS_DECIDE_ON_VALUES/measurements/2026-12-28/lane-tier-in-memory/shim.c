#define _GNU_SOURCE
#include <dlfcn.h>
#include <time.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdarg.h>
#include <sys/types.h>
#include <sys/stat.h>
#include <fcntl.h>
#include <dirent.h>
#include <spawn.h>
#include <pthread.h>
static long N[40],T[40];static const char*NM[40];
static long now(){struct timespec t;clock_gettime(CLOCK_THREAD_CPUTIME_ID,&t);return t.tv_sec*1000000000L+t.tv_nsec;}
#define W(i,ret,name,args,call) ret name args{static ret(*f)args;if(!f){f=dlsym(RTLD_NEXT,#name);NM[i]=#name;}long zz=now();ret r=f call;zz=now()-zz;__sync_fetch_and_add(&N[i],1);__sync_fetch_and_add(&T[i],zz);return r;}
W(0,ssize_t,read,(int a,void*b,size_t c),(a,b,c))
W(1,ssize_t,write,(int a,const void*b,size_t c),(a,b,c))
W(2,int,close,(int a),(a))
W(3,int,statx,(int a,const char*restrict b,int c,unsigned d,struct statx*restrict e),(a,b,c,d,e))
W(4,char*,realpath,(const char*restrict a,char*restrict b),(a,b))
W(5,int,mkdir,(const char*a,mode_t b),(a,b))
W(6,int,unlink,(const char*a),(a))
W(7,int,unlinkat,(int a,const char*b,int c),(a,b,c))
W(8,int,rename,(const char*a,const char*b),(a,b))
W(9,DIR*,opendir,(const char*a),(a))
W(10,struct dirent64*,readdir64,(DIR*a),(a))
W(11,int,rmdir,(const char*a),(a))
W(12,int,flock,(int a,int b),(a,b))
W(13,int,fsync,(int a),(a))
W(14,int,fdatasync,(int a),(a))
W(15,int,posix_spawnp,(pid_t*restrict a,const char*restrict b,const posix_spawn_file_actions_t*restrict c,const posix_spawnattr_t*restrict d,char*const*restrict e,char*const*restrict g),(a,b,c,d,e,g))
W(16,int,malloc_trim,(size_t a),(a))
W(17,int,pthread_create,(pthread_t*restrict a,const pthread_attr_t*restrict b,void*(*c)(void*),void*restrict d),(a,b,c,d))
W(18,int,pthread_join,(pthread_t a,void**b),(a,b))
W(19,int,ftruncate64,(int a,off64_t b),(a,b))
W(20,DIR*,fdopendir,(int a),(a))
W(21,int,closedir,(DIR*a),(a))
int open64(const char*p,int fl,...){va_list v;va_start(v,fl);int m=va_arg(v,int);va_end(v);static int(*f)(const char*,int,...);if(!f)f=dlsym(RTLD_NEXT,"open64");int i=(fl&O_CREAT)?31:30;NM[i]=i==31?"open-create":"open";long a=now();int r=f(p,fl,m);a=now()-a;__sync_fetch_and_add(&N[i],1);__sync_fetch_and_add(&T[i],a);return r;}
__attribute__((destructor))static void end(){struct timespec t;clock_gettime(CLOCK_PROCESS_CPUTIME_ID,&t);FILE*o=fopen(getenv("SHIMOUT"),"a");fprintf(o,"process cpu ms %.1f\n",t.tv_sec*1e3+t.tv_nsec/1e6);for(int i=0;i<40;i++)if(N[i])fprintf(o,"%-15s %8ld calls %9.1f ms %6.1f us\n",NM[i],N[i],T[i]/1e6,T[i]/1e3/N[i]);fclose(o);}
