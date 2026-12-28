// each program started, by name, and each fork, a line appended to $SPY
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <fcntl.h>
#include <unistd.h>
#include <pthread.h>
#include <errno.h>
static void say(const char*p){char*f=getenv("SPY");if(!f)return;char b[200];int n=snprintf(b,200,"%s%s\n",p,program_invocation_short_name);int d=open(f,O_WRONLY|O_APPEND|O_CREAT|O_CLOEXEC,0644);if(d>=0){(void)!write(d,b,n);close(d);}}
static void child(void){say("fork in ");}
__attribute__((constructor)) static void up(void){say("");pthread_atfork(0,0,child);}
