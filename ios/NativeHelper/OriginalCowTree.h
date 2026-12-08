/* Original-image experiment: resize existing game files; no new paths or system-file changes.
 * Called only on private, validated input and a mounted temporary image.
 * GPL-3.0, same license as the upstream local helper. */
#ifndef GARLIC_ORIGINAL_COW_TREE_H
#define GARLIC_ORIGINAL_COW_TREE_H
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/statvfs.h>
#include <unistd.h>

enum { COW_SHAPE=0, COW_APPLY=1, COW_VERIFY=2, COW_SHRINK=3 };
typedef struct {
    uint64_t growth, block, available;
    int known;
} cow_plan_t;
static _Thread_local char cow_detail[384];
static _Thread_local cow_plan_t cow_plan;

static int cow_fail(const char *reason,const char *rel,int code) {
    char safe[180]; size_t i=0;
    for(;rel&&rel[i]&&i<sizeof(safe)-1;i++) {
        unsigned char c=(unsigned char)rel[i];
        safe[i]=(c<32||c==127)?'?':(char)c;
    }
    safe[i]=0;
    snprintf(cow_detail,sizeof(cow_detail),"%s: %s (errno=%d)",reason,safe,code);
    return -1;
}
static void cow_capacity(const char *mount) {
    struct statvfs v;
    memset(&cow_plan,0,sizeof(cow_plan));
    cow_plan.block=1;
    if(statvfs(mount,&v)==0 && v.f_frsize>0 &&
       (uint64_t)v.f_bavail<=(uint64_t)v.f_blocks &&
       (uint64_t)v.f_bavail<=UINT64_MAX/(uint64_t)v.f_frsize) {
        cow_plan.block=(uint64_t)v.f_frsize;
        cow_plan.available=(uint64_t)v.f_bavail*cow_plan.block;
        cow_plan.known=1;
    }
}
static uint64_t cow_blocks(uint64_t n,uint64_t block) {
    return n/block+(n%block!=0);
}
static int cow_estimate(off_t desired,off_t old,const char *rel) {
    if(desired<0||old<0) return cow_fail("Invalid file size",rel,EINVAL);
    if(desired<=old) return 0;
    uint64_t n=cow_blocks((uint64_t)desired,cow_plan.block)-cow_blocks((uint64_t)old,cow_plan.block);
    if(n>(UINT64_MAX-cow_plan.growth)/cow_plan.block) return cow_fail("Growth estimate overflow",rel,EOVERFLOW);
    cow_plan.growth+=n*cow_plan.block;
    return 0;
}
static int cow_growth_fits(uint64_t growth,uint64_t available,int known) {
    return !known || growth<=available;
}
static int cow_system(const char *rel) {
    return strcmp(rel,"sce_sys")==0 || strncmp(rel,"sce_sys/",8)==0;
}
static int cow_skip(const char *rel, int reverse) {
    return !strcmp(rel,"sce_sys/param.sfo") ||
           (!reverse && (!strcmp(rel,"chives.json") || !strcmp(rel,"PS5IMAGE")));
}
/* Preserve inode and mode. Native writes extend, native truncate shrinks.
 * Always verify the requested size and contents; never edit image headers. */
static int cow_file(const char *source,const char *dest,const char *rel,
                    off_t size,off_t old_size,int apply) {
    unsigned char a[8192],b[8192];
    const char *why="Open source"; int saved=0;
    int s=open(source,O_RDONLY|O_NOFOLLOW),d=-1,rc=-1;
    if(s<0) return cow_fail(why,rel,errno);
    why="Open mounted file";
    d=open(dest,(apply?O_RDWR:O_RDONLY)|O_NOFOLLOW);
    if(d<0) goto done;
    struct stat sa,sb;
    why="Validate open files";
    if(fstat(s,&sa)||fstat(d,&sb)) goto done;
    if(!S_ISREG(sa.st_mode)||!S_ISREG(sb.st_mode)||sa.st_size!=size||sb.st_size!=old_size||
       sa.st_nlink!=1||sb.st_nlink!=1) {errno=EINVAL;goto done;}
    if(!apply&&size!=old_size) {why="Read-back size mismatch";errno=EINVAL;goto done;}
    for(off_t off=0;off<size;) {
        size_t n=(size-off)<(off_t)sizeof(a)?(size_t)(size-off):sizeof(a);
        size_t existing=off>=old_size?0:((old_size-off)<(off_t)n?(size_t)(old_size-off):n);
        why="Read source bytes";
        if(pread(s,a,n,off)!=(ssize_t)n) goto done;
        why="Read mounted bytes";
        if(existing&&pread(d,b,existing,off)!=(ssize_t)existing) goto done;
        if(existing!=n||memcmp(a,b,existing)) {
            if(!apply) {why="Read-back content mismatch";errno=EIO;goto done;}
            why="Native write failed (check free PFS capacity)";
            if(pwrite(d,a,n,off)!=(ssize_t)n) goto done;
        }
        off+=(off_t)n;
    }
    if(apply&&size<old_size) {
        why="Native shrink failed";
        if(ftruncate(d,size)) goto done;
    }
    if(apply) {why="Native flush failed";if(fsync(d)) goto done;}
    why="Verify final file size";
    if(fstat(d,&sb)) goto done;
    if(sb.st_size!=size) {errno=EIO;goto done;}
    rc=0;
done:
    if(rc<0) saved=errno;
    if(d>=0&&close(d)&&rc==0) {rc=-1;saved=errno;why="Close mounted file";}
    if(close(s)&&rc==0) {rc=-1;saved=errno;why="Close source file";}
    return rc<0?cow_fail(why,rel,saved):0;
}
/* Symmetric shape checks; system files must be byte-identical. */
static int cow_walk(const char *source,const char *dest,const char *prefix,
                    int depth,int reverse,int phase,unsigned *count,int estimate) {
    if (depth>12) return cow_fail("Directory depth limit",prefix,EOVERFLOW);
    DIR *dir=opendir(source);
    if (!dir) return cow_fail("Open directory",prefix,errno);
    int rc=0;
    for (;;) {
        errno=0;
        struct dirent *e=readdir(dir);
        if (!e) { if(errno) rc=cow_fail("Read directory",prefix,errno); break; }
        if (!strcmp(e->d_name,".")||!strcmp(e->d_name,"..")) continue;
        char rel[512],sp[1024],dp[1024];
        int rn=snprintf(rel,sizeof(rel),"%s%s%s",prefix,*prefix?"/":"",e->d_name);
        if (rn<0||rn>=(int)sizeof(rel)||++*count>10000) {rc=cow_fail("Path or entry limit",prefix,EOVERFLOW);break;}
        if (cow_skip(rel,reverse)) continue;
        int sn=snprintf(sp,sizeof(sp),"%s/%s",source,e->d_name);
        int dn=snprintf(dp,sizeof(dp),"%s/%s",dest,e->d_name);
        struct stat a,b;
        if(sn<0||dn<0||sn>=(int)sizeof(sp)||dn>=(int)sizeof(dp)) {rc=cow_fail("Path limit",rel,EOVERFLOW);break;}
        if(lstat(sp,&a)||lstat(dp,&b)) {rc=cow_fail(reverse?"Missing workspace path":"Missing original path",rel,errno);break;}
        if(S_ISDIR(a.st_mode)&&S_ISDIR(b.st_mode)) {
            if(cow_walk(sp,dp,rel,depth+1,reverse,phase,count,estimate)) {rc=-1;break;}
        } else if(S_ISREG(a.st_mode)&&S_ISREG(b.st_mode)&&a.st_nlink==1&&b.st_nlink==1) {
            if(cow_system(rel)) {
                if(a.st_size!=b.st_size) {rc=cow_fail("Protected system-file size changed",rel,EINVAL);break;}
                if(cow_file(sp,dp,rel,a.st_size,b.st_size,0)) {rc=-1;break;}
            } else if(phase==COW_VERIFY) {
                if(cow_file(sp,dp,rel,a.st_size,b.st_size,0)) {rc=-1;break;}
            } else if(!reverse&&estimate) {
                if(cow_estimate(a.st_size,b.st_size,rel)) {rc=-1;break;}
            } else if(!reverse&&((phase==COW_SHRINK&&a.st_size<b.st_size)||phase==COW_APPLY)) {
                if(cow_file(sp,dp,rel,a.st_size,b.st_size,1)) {rc=-1;break;}
            }
        } else {rc=cow_fail("File type or link mismatch",rel,EINVAL);break;}
    }
    if(closedir(dir)&&rc==0) rc=cow_fail("Close directory",prefix,errno);
    return rc;
}
static int cow_walk_pair(const char *input,const char *mount,int phase,int estimate) {
    unsigned count=0;
    if(cow_walk(input,mount,"",0,0,phase,&count,estimate)) return -1;
    count=0;
    return cow_walk(mount,input,"",0,1,COW_SHAPE,&count,0);
}
static int cow_tree(const char *input,const char *mount,int phase) {
    cow_detail[0]=0;
    if(phase==COW_APPLY) {
        // Verify both trees before writes to the private copy. Shrink first
        // so only actually reclaimed space is counted as available.
        if(cow_walk_pair(input,mount,COW_SHAPE,0)) return -1;
        if(cow_walk_pair(input,mount,COW_SHRINK,0)) return -1;
        cow_capacity(mount);
        if(cow_walk_pair(input,mount,COW_SHAPE,1)) return -1;
        if(!cow_growth_fits(cow_plan.growth,cow_plan.available,cow_plan.known)) {
            snprintf(cow_detail,sizeof(cow_detail),
                     "Insufficient reported PFS capacity: estimated growth=%llu available=%llu bytes",
                     (unsigned long long)cow_plan.growth,(unsigned long long)cow_plan.available);
            return -1;
        }
    }
    return cow_walk_pair(input,mount,phase,0);
}
#endif
