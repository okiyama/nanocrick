/* LD_PRELOAD: number the file calls of a process; before call N run a shell command.
 * MEDDLE_DIR   only calls whose path begins with it count
 * MEDDLE_LOG   append "n op path" for every counted call
 * MEDDLE_AT    call number; MEDDLE_CMD the command, run with sh to its end while the calling thread waits
 * MEDDLE_KEY   instead of a number: op:suffix:k, the k-th call of that op on a path with that suffix
 * MEDDLE_STAMP a file that gets a byte when the command has run */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <fcntl.h>
#include <stdarg.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <errno.h>
#include <limits.h>
#include <spawn.h>
#include <sys/wait.h>
#include <sys/stat.h>
#include <sys/syscall.h>
#include <pthread.h>
static pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER;
static long n, kseen; static int done;
static __thread int inside;
static void raw_append(const char *f, const char *s, size_t l){int d=syscall(SYS_openat,AT_FDCWD,f,O_WRONLY|O_CREAT|O_APPEND,0644);if(d>=0){syscall(SYS_write,d,s,l);syscall(SYS_close,d);}}
static void fire(void){
  const char *c=getenv("MEDDLE_CMD"); if(!c) return;
  char *av[]={"sh","-c",(char*)c,0}; char *ev[]={"PATH=/usr/bin:/bin",0}; pid_t p; int st;
  if(posix_spawn(&p,"/bin/sh",0,0,av,ev)==0) while(waitpid(p,&st,0)<0&&errno==EINTR);
  const char *s=getenv("MEDDLE_STAMP"); if(s) raw_append(s,"x",1);
}
static void hit(const char *op,const char *path){
  if(inside||!path) return; int e=errno; inside=1;
  const char *d=getenv("MEDDLE_DIR");
  if(!d||strncmp(path,d,strlen(d))==0){
    pthread_mutex_lock(&mu); long me=++n; int go=0;
    const char *l=getenv("MEDDLE_LOG"); if(l){char b[PATH_MAX+64];int k=snprintf(b,sizeof b,"%ld %s %s\n",me,op,path);raw_append(l,b,k);}
    const char *a=getenv("MEDDLE_AT"); if(a&&!done&&me==atol(a)) go=1;
    const char *k=getenv("MEDDLE_KEY");
    if(k&&!done){char o[32],s[256];long w; if(sscanf(k,"%31[^:]:%255[^:]:%ld",o,s,&w)==3){size_t pl=strlen(path),sl=strlen(s);
      if(!strcmp(o,op)&&pl>=sl&&!strcmp(path+pl-sl,s)&&++kseen==w) go=1;}}
    if(go) done=1;
    pthread_mutex_unlock(&mu); if(go) fire();
  } inside=0; errno=e;
}
static void hitfd(const char *op,int fd){ if(inside||fd<3) return; char l[64],p[PATH_MAX]; int e=errno; snprintf(l,64,"/proc/self/fd/%d",fd); ssize_t r=readlink(l,p,sizeof p-1); errno=e; if(r>0&&p[0]=='/'){p[r]=0; hit(op,p);} }
#define NX(r,name,...) static r(*f)(__VA_ARGS__); if(!f) f=dlsym(RTLD_NEXT,name)
#define OPENF(nm) int nm(const char*p,int fl,...){va_list v;va_start(v,fl);int m=va_arg(v,int);va_end(v);NX(int,#nm,const char*,int,...);hit("open",p);return f(p,fl,m);}
OPENF(open) OPENF(open64)
#define OPENAT(nm) int nm(int d,const char*p,int fl,...){va_list v;va_start(v,fl);int m=va_arg(v,int);va_end(v);NX(int,#nm,int,const char*,int,...);hit("open",p);return f(d,p,fl,m);}
OPENAT(openat) OPENAT(openat64)
ssize_t read(int d,void*b,size_t c){NX(ssize_t,"read",int,void*,size_t);hitfd("read",d);return f(d,b,c);}
ssize_t write(int d,const void*b,size_t c){NX(ssize_t,"write",int,const void*,size_t);hitfd("write",d);return f(d,b,c);}
ssize_t pread64(int d,void*b,size_t c,off64_t o){NX(ssize_t,"pread64",int,void*,size_t,off64_t);hitfd("pread",d);return f(d,b,c,o);}
ssize_t pwrite64(int d,const void*b,size_t c,off64_t o){NX(ssize_t,"pwrite64",int,const void*,size_t,off64_t);hitfd("pwrite",d);return f(d,b,c,o);}
int ftruncate64(int d,off64_t l){NX(int,"ftruncate64",int,off64_t);hitfd("ftruncate",d);return f(d,l);}
int fsync(int d){NX(int,"fsync",int);hitfd("fsync",d);return f(d);}
int fdatasync(int d){NX(int,"fdatasync",int);hitfd("fdatasync",d);return f(d);}
int flock(int d,int o){NX(int,"flock",int,int);hitfd(o&8?"unlock":"flock",d);return f(d,o);}
int rename(const char*a,const char*b){NX(int,"rename",const char*,const char*);hit("rename",a);return f(a,b);}
int unlink(const char*a){NX(int,"unlink",const char*);hit("unlink",a);return f(a);}
int mkdir(const char*a,mode_t m){NX(int,"mkdir",const char*,mode_t);hit("mkdir",a);return f(a,m);}
int stat64(const char*a,struct stat64*s){NX(int,"stat64",const char*,struct stat64*);hit("stat",a);return f(a,s);}
int lstat64(const char*a,struct stat64*s){NX(int,"lstat64",const char*,struct stat64*);hit("lstat",a);return f(a,s);}
int statx(int d,const char*__restrict a,int fl,unsigned m,struct statx*__restrict s){NX(int,"statx",int,const char*,int,unsigned,struct statx*);if(a&&*a)hit("stat",a);else hitfd("fstat",d);return f(d,a,fl,m,s);}
char*realpath(const char*__restrict a,char*__restrict b){NX(char*,"realpath",const char*,char*);hit("realpath",a);return f(a,b);}
