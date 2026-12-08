/* Experimental same-slot CoW re-encryption using a private original copy.
 * No new PFS formatter or conversion ioctl is used. Never publish a partial
 * image: all shape, system metadata, payload and geometry checks must pass. */
#include "original_cow_tree.h"
static int cow_geometry_equal(const chives_geometry_t *a,const chives_geometry_t *b) {
    return a->version==b->version && a->block_size_bytes==b->block_size_bytes &&
           a->block_count==b->block_count && a->original_image_size_bytes==b->original_image_size_bytes &&
           a->mode_raw==b->mode_raw && a->backup_header_count==b->backup_header_count &&
           a->has_fs_ext==b->has_fs_ext && a->fs_ext==b->fs_ext && !a->is_ps4 && !b->is_ps4;
}
static int cow_read_exact(const char *path,const uint8_t *expected,size_t size) {
    uint8_t actual[0x8000];
    if (!size||size>sizeof(actual)) return -1;
    int fd=open(path,O_RDONLY|O_NOFOLLOW);
    if(fd<0) return -1;
    struct stat st;
    int ok=!fstat(fd,&st)&&S_ISREG(st.st_mode)&&st.st_size==(off_t)size&&
           read(fd,actual,size)==(ssize_t)size&&!memcmp(actual,expected,size);
    if(close(fd)) ok=0;
    return ok?0:-1;
}
static int process_original_cow(worker_config_t *cfg,const char *job_id,
                                const char *work_dir,const char *files_dir,
                                const char *account_id,int change_title,int is_ps4_job) {
    static _Thread_local chives_geometry_t expected,actual;
    static _Thread_local uint8_t sfo[0x8000],check[0x8000];
    char original[MAX_PATH_LEN],img[MAX_PATH_LEN],uploaded_sfo[MAX_PATH_LEN];
    char mounted_sfo[MAX_PATH_LEN],result_dir[MAX_PATH_LEN],result_save[MAX_PATH_LEN],zip[MAX_PATH_LEN];
    uint8_t account[8];
    const char *stage="input";
    int staged=0,rc=-1,len;
    cow_detail[0]=0;
    memset(&expected,0,sizeof(expected));memset(&actual,0,sizeof(actual));
    if(!g_local_job_active||is_ps4_job||change_title||save_is_mounted()||
       account_id_to_sfo_bytes(account_id,account)<0||
       chives_read_file(files_dir,&expected)!=1||!expected.has_fs_ext||!expected.fs_ext||
       !expected.encrypted_name[0]||!chives_path_safe(expected.encrypted_name)||
       strchr(expected.encrypted_name,'/')||expected.encrypted_name[0]=='.') goto failed;
    if(snprintf(original,sizeof(original),"%s/PS5IMAGE",files_dir)>=(int)sizeof(original)||
       snprintf(uploaded_sfo,sizeof(uploaded_sfo),"%s/sce_sys/param.sfo",files_dir)>=(int)sizeof(uploaded_sfo)||
       snprintf(img,sizeof(img),"/data/save_files/_local_%s_%s",job_id,expected.encrypted_name)>=(int)sizeof(img)) goto failed;
    stage="original geometry";
    if(local_validate_image(original,0)||chives_read_image(original,&actual)<0||
       !cow_geometry_equal(&expected,&actual)) goto failed;
    stage="private copy";
    if(local_stage_file(img)) goto failed;
    staged=1;
    if(copy_file(original,img)<0||chives_read_image(img,&actual)<0||!cow_geometry_equal(&expected,&actual)) goto failed;
    stage="protected source metadata";
    len=ps5param_read_sfo(img,sfo,sizeof(sfo));
    if(len<=0||cow_read_exact(uploaded_sfo,sfo,(size_t)len)<0) goto failed;
    worker_log(cfg,job_id,"INFO","Experimental original CoW image: geometry and protected metadata matched.");
    stage="mount original copy";
    if(save_mount(img)<0) goto failed;
    const char *mnt=save_get_mount_point();
    stage="workspace shape and system files";
    if(cow_tree(files_dir,mnt,COW_SHAPE)<0) goto failed;
    stage="write and verify existing game files";
    if(cow_tree(files_dir,mnt,COW_APPLY)<0) goto failed;
    if(cow_plan.known)
        worker_logf(cfg,job_id,"INFO","Original CoW capacity: estimated growth=%llu reported available=%llu bytes",
                    (unsigned long long)cow_plan.growth,(unsigned long long)cow_plan.available);
    else worker_log(cfg,job_id,"WARNING","Mounted PFS capacity report unavailable; native allocation and read-back checks remain enforced.");
    if(cow_tree(files_dir,mnt,COW_VERIFY)<0) goto failed;
    stage="account metadata";
    if(snprintf(mounted_sfo,sizeof(mounted_sfo),"%s/sce_sys/param.sfo",mnt)>=(int)sizeof(mounted_sfo)||
       patch_sfo_account_bytes(sfo,(size_t)len,account)<0||
       install_sfo_file(mounted_sfo,sfo,(uint32_t)len)<0||
       cow_read_exact(mounted_sfo,sfo,(size_t)len)<0) goto failed;
    stage="unmount and protected metadata write";
    if(save_unmount()<0||ps5param_write_sfo(img,sfo,(uint32_t)len)<0) goto failed;
    stage="verify geometry and remount";
    if(chives_read_image(img,&actual)<0||!cow_geometry_equal(&expected,&actual)||save_mount(img)<0) goto failed;
    stage="read back game files";
    if(cow_tree(files_dir,save_get_mount_point(),COW_VERIFY)<0||save_unmount()<0) goto failed;
    stage="final protected metadata and geometry";
    if(ps5param_read_sfo(img,check,sizeof(check))!=len||memcmp(sfo,check,(size_t)len)||
       chives_read_image(img,&actual)<0||!cow_geometry_equal(&expected,&actual)) goto failed;
    worker_log(cfg,job_id,"INFO","Original CoW image: remount payload, protected SFO and geometry verified.");
    stage="publish";
    if(snprintf(result_dir,sizeof(result_dir),"%s/result",work_dir)>=(int)sizeof(result_dir)||
       snprintf(result_save,sizeof(result_save),"%s/%s",result_dir,expected.encrypted_name)>=(int)sizeof(result_save)||
       snprintf(zip,sizeof(zip),"%s/result.zip",work_dir)>=(int)sizeof(zip)) goto failed;
    if(mkdir(result_dir,0777)<0||local_publish_save(img,result_save,0,copy_file)<0||
       zip_create_from_dir(result_dir,zip)<0||worker_upload_result(cfg,job_id,zip)<0) goto failed;
    worker_log(cfg,job_id,"INFO","Experimental original CoW encryption complete.");
    rc=0;
failed:
    if(rc<0) {
        if(staged&&save_is_mounted()) save_unmount();
        if(staged) local_discard_staged(img);
        if(cow_detail[0]) worker_logf(cfg,job_id,"ERROR","Original CoW detail: %s",cow_detail);
        worker_logf(cfg,job_id,"ERROR","Original CoW image experiment rejected at %s; no verified result published",stage);
    }
    return rc;
}
