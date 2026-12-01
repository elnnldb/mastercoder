/*
 * Lab 04-02 — is directory (stat)
 *
 * WHY: S_ISDIR gates recursion and mkdir decisions. Mode bits also carry
 * permission info used with umask and access checks.
 *
 * FAILURE MODES:
 *   - missing_path: ENOENT
 *   - file_as_dir: opening a regular file as a directory walk root
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static int is_dir_path(const char *path, mode_t *mode_out) {
    struct stat st;
    if (stat(path, &st) != 0)
        return -1;
    if (mode_out)
        *mode_out = st.st_mode;
    return S_ISDIR(st.st_mode) ? 1 : 0;
}

static int mkdir_temp(char *path, size_t n) {
    if (n < 40)
        return -1;
    /* mkdtemp needs the XXXXXX template in-place */
    snprintf(path, n, "/tmp/mc_unix_04d_XXXXXX");
    if (!mkdtemp(path))
        return -1;
    return 0;
}

int main(void) {
    assert(S_ISDIR(S_IFDIR | 0755));
    assert(!S_ISDIR(S_IFREG | 0644));

    char dpath[64];
    assert(mkdir_temp(dpath, sizeof dpath) == 0);

    mode_t mode = 0;
    assert(is_dir_path(dpath, &mode) == 1);
    assert(S_ISDIR(mode));

    /* Nested file inside dir is not a directory */
    char fpath[96];
    snprintf(fpath, sizeof fpath, "%s/leaf", dpath);
    int fd = open(fpath, O_CREAT | O_WRONLY | O_TRUNC, 0600);
    assert(fd >= 0);
    assert(write(fd, "x", 1) == 1);
    assert(close(fd) == 0);
    assert(is_dir_path(fpath, &mode) == 0);
    assert(S_ISREG(mode));

    /* FAILURE: missing_path */
    errno = 0;
    char miss[96];
    snprintf(miss, sizeof miss, "%s/nope", dpath);
    assert(is_dir_path(miss, &mode) == -1);
    assert(errno == ENOENT);

    unlink(fpath);
    rmdir(dpath);
    puts("04-02 OK");
    return 0;
}
