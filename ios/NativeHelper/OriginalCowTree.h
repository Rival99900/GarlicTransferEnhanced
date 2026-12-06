/* Original-image experiment: no new paths, sizes, or system-file changes.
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
#include <unistd.h>

enum { COW_SHAPE=0, COW_APPLY=1, COW_VERIFY=2 };
static int cow_system(const char *rel) {
    return strcmp(rel,"sce_sys")==0 || strncmp(rel,"sce_sys/",8)==0;
}
static int cow_skip(const char *rel, int reverse) {
    return !strcmp(rel,"sce_sys/param.sfo") ||
           (!reverse && (!strcmp(rel,"chives.json") || !strcmp(rel,"PS5IMAGE")));
}
/* Overwrite only existing bytes; retain the inode, permissions and size. */
static int cow_file(const char *source,const char *dest,off_t size,int apply) {
    unsigned char a[8192],b[8192];
    int s=open(source,O_RDONLY|O_NOFOLLOW),d=-1,rc=-1;
    if (s<0) return -1;
    d=open(dest,(apply?O_RDWR:O_RDONLY)|O_NOFOLLOW);
    if (d<0) goto done;
    struct stat sa,sb;
    if (fstat(s,&sa)||fstat(d,&sb)||!S_ISREG(sa.st_mode)||!S_ISREG(sb.st_mode)||
        sa.st_size!=size||sb.st_size!=size) goto done;
    for (off_t off=0;off<size;) {
        size_t n=(size-off)<(off_t)sizeof(a)?(size_t)(size-off):sizeof(a);
        if (pread(s,a,n,off)!=(ssize_t)n||pread(d,b,n,off)!=(ssize_t)n) goto done;
        if (memcmp(a,b,n)) {
            if (!apply||pwrite(d,a,n,off)!=(ssize_t)n) goto done;
        }
        off+=(off_t)n;
    }
    if (apply && fsync(d)) goto done;
    if (fstat(d,&sb)||sb.st_size!=size) goto done;
    rc=0;
done:
    if (d>=0 && close(d)) rc=-1;
    if (close(s)) rc=-1;
    return rc;
}
/* Symmetric shape walk before writes and after remount; no symlinks,
 * extra files, resized files, or changes to sce_sys. */
static int cow_walk(const char *source,const char *dest,const char *prefix,
                    int depth,int reverse,int phase,unsigned *count) {
    if (depth>12) return -1;
    DIR *dir=opendir(source);
    if (!dir) return -1;
    int rc=0;
    for (;;) {
        errno=0;
        struct dirent *e=readdir(dir);
        if (!e) { if(errno) rc=-1; break; }
        if (!strcmp(e->d_name,".")||!strcmp(e->d_name,"..")) continue;
        char rel[512],sp[1024],dp[1024];
        int rn=snprintf(rel,sizeof(rel),"%s%s%s",prefix,*prefix?"/":"",e->d_name);
        if (rn<0||rn>=(int)sizeof(rel)||++*count>10000) {rc=-1;break;}
        if (cow_skip(rel,reverse)) continue;
        int sn=snprintf(sp,sizeof(sp),"%s/%s",source,e->d_name);
        int dn=snprintf(dp,sizeof(dp),"%s/%s",dest,e->d_name);
        struct stat a,b;
        if(sn<0||dn<0||sn>=(int)sizeof(sp)||dn>=(int)sizeof(dp)||
           lstat(sp,&a)||lstat(dp,&b)) {rc=-1;break;}
        if(S_ISDIR(a.st_mode)&&S_ISDIR(b.st_mode)) {
            if(cow_walk(sp,dp,rel,depth+1,reverse,phase,count)) {rc=-1;break;}
        } else if(S_ISREG(a.st_mode)&&S_ISREG(b.st_mode)&&a.st_size==b.st_size) {
            if(cow_system(rel)||phase==COW_VERIFY||phase==COW_APPLY) {
                if(cow_file(sp,dp,a.st_size,phase==COW_APPLY&&!cow_system(rel))) {rc=-1;break;}
            }
        } else {rc=-1;break;}
    }
    if(closedir(dir)) rc=-1;
    return rc;
}
static int cow_tree(const char *input,const char *mount,int phase) {
    unsigned count=0;
    if(cow_walk(input,mount,"",0,0,phase,&count)) return -1;
    count=0;
    return cow_walk(mount,input,"",0,1,COW_SHAPE,&count);
}
#endif
