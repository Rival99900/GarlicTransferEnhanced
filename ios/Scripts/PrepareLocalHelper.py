#!/usr/bin/env python3
"""Prepare the maintained local helper from pinned GPL source.
Selective port of v1.7.5 shared-engine isolation fixes; not the server worker.
Every patch requires its expected upstream anchor.
"""
import pathlib
import sys
import re

root = pathlib.Path(sys.argv[1])
def edit(name, old, new, count=1):
    path = root / name
    text = path.read_text()
    if text.count(old) != count:
        raise RuntimeError(f"{name}: expected {count} anchors, got {text.count(old)}: {old[:100]}")
    path.write_text(text.replace(old, new))

edit("Makefile", "v1.6.6-local3", "v1.7.5-local-ios3")
edit("src/ps5/pfs_rebuild.c", "static legacy_creation_t g_legacy_creation;", "static _Thread_local legacy_creation_t g_legacy_creation;")
edit("src/ps5/chives_io.c", "static uint8_t sfo[0x8000];", "static _Thread_local uint8_t sfo[0x8000];", 2)
for name in ("real_sfo", "buf", "actual", "check_sfo"):
    edit("src/ps5/worker.c", f"static uint8_t {name}[0x8000];", f"static _Thread_local uint8_t {name}[0x8000];")
edit("src/ps5/worker.c", "static char saves[64][MAX_PATH_LEN];", "static _Thread_local char saves[64][MAX_PATH_LEN];", 2)
edit("src/ps5/chives_io.c", "    if (actual.version != expected->version ||", """    garlic_log("[Garlic] Created PFS file size=%llu expected=%llu fs_ext=%x/%x backup=%u/%u\\n",
               (unsigned long long)actual.original_image_size_bytes,
               (unsigned long long)expected->original_image_size_bytes,
               actual.fs_ext, expected->fs_ext, actual.backup_header_count,
               expected->backup_header_count);
    if (actual.version != expected->version ||""")
# Firmware is read via the pinned SDK; do not trust a kernel spoofed version.
# Retain an empty firmware string when the SDK cannot obtain valid BCD digits.
edit("src/local_shutdown.h", "void local_shutdown_init(void);", "void local_shutdown_init(void);\nvoid local_shutdown_set_firmware(unsigned int raw);")
edit("src/local_shutdown.c", "static char instance_id[33];", """static char instance_id[33];
static char firmware[8];
void local_shutdown_set_firmware(unsigned int raw) {
    unsigned int major = (raw >> 24) & 255, minor = (raw >> 16) & 255;
    firmware[0] = 0;
    if (!major || (major >> 4) > 9 || (major & 15) > 9 ||
        (minor >> 4) > 9 || (minor & 15) > 9) return;
    snprintf(firmware, sizeof(firmware), "%x.%02x", major, minor);
}""")
edit("src/local_shutdown.c", '        "\\"instance_id\\":\\"%s\\",\\"shutdown_port\\":%d,\\"owns_ppr\\":%s,"', '        "\\"helper_version\\":\\"v1.7.5-local-ios3\\",\\"firmware\\":\\"%s\\","\n        "\\"instance_id\\":\\"%s\\",\\"shutdown_port\\":%d,\\"owns_ppr\\":%s,"')
edit("src/local_shutdown.c", '        instance_id, control_started ? control_port : 0, owns_ppr ? "true" : "false",', '        firmware, instance_id, control_started ? control_port : 0, owns_ppr ? "true" : "false",')
edit("src/local_main.c", "    local_shutdown_init();", "    local_shutdown_init();\n    local_shutdown_set_firmware(kernel_get_fw_version());")
# Preserve all existing conversion and verification logic. Report the precise
# failing stage plus the actual return code through the existing job log/status.
p = root / "src/ps5/pfs_rebuild.c"
src = p.read_text()
start = src.index("int chives_ppr_convert_cow(")
end = src.index("\n}\n", start) + 3
fn = src[start:end]
def stage(old, new):
    global fn
    if fn.count(old) != 1: raise RuntimeError("CoW anchor mismatch: " + old)
    fn = fn.replace(old, new)
stage("    if (!path ||", '    cow_stage = "geometry-input";\n    if (!path ||')
stage("    chives_geometry_t before;", '    cow_stage = "pre-conversion-geometry";\n    chives_geometry_t before;')
stage("    int image = open(path, O_WRONLY);", '    cow_stage = "open-image";\n    int image = open(path, O_WRONLY);')
stage("    int resize_result = ftruncate", '    cow_stage = "resize-image";\n    int resize_result = ftruncate')
stage('    int fd = open("/dev/pfsctldev", O_RDONLY);', '    cow_stage = "open-pfs-device";\n    int fd = open("/dev/pfsctldev", O_RDONLY);')
stage("    int ret = ioctl", '    cow_stage = "native-conversion";\n    int ret = ioctl')
stage("    return chives_verify_created(path, expected) < 0 ? -EIO : 0;", '    cow_stage = "post-conversion-geometry";\n    int verified = chives_verify_created(path, expected);\n    if (verified < 0) return -EIO;\n    cow_stage = "complete";\n    return 0;')
p.write_text(src[:start] + 'static _Thread_local const char *cow_stage = "not-run";\nconst char *chives_cow_stage(void) { return cow_stage; }\n' + fn + src[end:])
edit("src/ps5/pfs_rebuild.h", "int chives_ppr_convert_cow(", "const char *chives_cow_stage(void);\nint chives_ppr_convert_cow(")
edit("src/ps5/worker.c", """    if (!is_ps4_job && has_chives && original_geometry.fs_ext && !use_original &&
        chives_ppr_convert_cow(img_path, &original_geometry) < 0) {
        local_discard_staged(img_path);
        worker_log(cfg, job_id, "ERROR", "Cannot finalize the populated CoW image");
        return -1;
    }""", """    if (!is_ps4_job && has_chives && original_geometry.fs_ext && !use_original) {
        int cow_result = chives_ppr_convert_cow(img_path, &original_geometry);
        if (cow_result < 0) {
            local_discard_staged(img_path);
            worker_logf(cfg, job_id, "ERROR",
                "Cannot finalize the populated CoW image: stage=%s rc=%d blocks=%llu block_bytes=%u fs_ext=%u backup=%u",
                chives_cow_stage(), cow_result, (unsigned long long)original_geometry.block_count,
                original_geometry.block_size_bytes, original_geometry.fs_ext,
                original_geometry.backup_header_count);
            return -1;
        }
    }""")
# An opt-in native experiment; the existing creation/conversion path is unchanged.
assets = pathlib.Path(__file__).resolve().parents[1] / "NativeHelper"
(root / "src/ps5/original_cow_tree.h").write_text((assets / "OriginalCowTree.h").read_text())
(root / "src/ps5/original_cow_worker.inc").write_text((assets / "OriginalCowWorker.inc").read_text())
edit("src/ps5/worker.c", "static int process_encrypt(worker_config_t *cfg,", '#include "original_cow_worker.inc"\n\nstatic int process_encrypt(worker_config_t *cfg,')
edit("src/ps5/worker.c", """    chives_geometry_t original_geometry = {0};
    int has_chives = chives_read_file(files_dir, &original_geometry);""", """    int reuse_original_cow = 0;
    json_get_bool(params, "reuse_original_cow", &reuse_original_cow);
    if (reuse_original_cow)
        return process_original_cow(cfg, job_id, work_dir, files_dir, account_id, change_title, is_ps4_job);

    chives_geometry_t original_geometry = {0};
    int has_chives = chives_read_file(files_dir, &original_geometry);""")
edit("src/local_shutdown.c", '\\"capabilities\\":[\\"target_title_id\\",\\"ps4\\"%s]}', '\\"capabilities\\":[\\"target_title_id\\",\\"ps4\\",\\"original_cow_reuse\\",\\"original_cow_resize\\"%s]}')
# Record local provenance without presenting the upstream binary's metadata as
# validation of our modified source.
(root / "GARLICTRANSFER-IOS-PROVENANCE.txt").write_text(
    "Experimental v1.7.5-local-ios3\n"
    "Local base: earthonion/GarlicTransfer dad7aa1d01efaa408ffa85910e44985a1c5a0b11 poc/local_worker\n"
    "Selective shared-engine changes: earthonion/garlic-worker 6426841d58a53dae280b148c0b86b4afc3afb62e (v1.7.5)\n"
    "Server HTTP concurrency and routing are not ported. Local serialization and validation remain.\n"
    "Firmware greeting, CoW diagnostics and opt-in original-image experiment are GarlicTransfer iOS changes.\n"
    "GPL-3.0; upstream LICENSE retained. Upstream binary metadata is historical only.\n"
    "No PS5 hardware verification is implied by cross-compilation.\n"
)
