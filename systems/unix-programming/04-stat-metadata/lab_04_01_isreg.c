/*
 * Lab 04-01 — is regular file (stat)
 *
 * WHY: S_ISREG distinguishes regular files from dirs/devices/sockets. Size
 * from st_size is meaningful for regular files.
 *
 * FAILURE MODES:
 *   - missing_path: stat → ENOENT
 *   - type_confusion: treating a directory as a regular file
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

static int is_reg_path(const char *path, off_t *size_out) {
    struct stat st;
    if (stat(path, &st) != 0)
        return -1; /* errno set — FAILURE: missing_path etc. */
    if (!S_ISREG(st.st_mode))
        return 0;
    if (size_out)
        *size_out = st.st_size;
    return 1;
}

static int mode_is_reg(mode_t m) {
    return S_ISREG(m) != 0;
}

int main(void) {
    assert(mode_is_reg(S_IFREG | 0644));
    assert(!mode_is_reg(S_IFDIR | 0755));
    assert(!mode_is_reg(S_IFLNK | 0777));

    char path[64];
    memcpy(path, "/tmp/mc_unix_04_XXXXXX", 23);
    int fd = mkstemp(path);
    assert(fd >= 0);
    const char *body = "regular-file-bytes";
    assert(write(fd, body, strlen(body)) == (ssize_t)strlen(body));
    assert(close(fd) == 0);

    off_t sz = -1;
    assert(is_reg_path(path, &sz) == 1);
    assert(sz == (off_t)strlen(body));

    /* Directory is not regular */
    assert(is_reg_path("/tmp", &sz) == 0);

    /* FAILURE: missing_path */
    errno = 0;
    assert(is_reg_path("/tmp/mc_unix_04_no_such_file_zzz", &sz) == -1);
    assert(errno == ENOENT);

    unlink(path);
    puts("04-01 OK");
    return 0;
}
