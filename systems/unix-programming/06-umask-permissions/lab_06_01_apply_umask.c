/*
 * Lab 06-01 — apply umask
 *
 * WHY: creat/open mode bits are masked by the process umask. Always restore
 * the previous umask after temporary changes.
 *
 * FAILURE MODES:
 *   - umask_not_restored: leaking a restrictive/permissive mask
 *   - mode_mismatch: expecting requested mode without clearing umask bits
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static mode_t apply_umask(mode_t req, mode_t mask) {
    return req & ~mask;
}

static mode_t creat_with_umask(const char *path, mode_t req, mode_t mask) {
    mode_t old = umask(mask);
    int fd = open(path, O_CREAT | O_WRONLY | O_TRUNC | O_EXCL, req);
    umask(old); /* always restore — FAILURE: umask_not_restored */
    if (fd < 0)
        return (mode_t)-1;
    close(fd);
    struct stat st;
    if (stat(path, &st) != 0)
        return (mode_t)-1;
    return st.st_mode & 0777;
}

int main(void) {
    assert(apply_umask(0666, 0022) == 0644);
    assert(apply_umask(0777, 0077) == 0700);
    assert(apply_umask(0666, 0077) == 0600);

    mode_t saved = umask(0);
    umask(saved); /* sample current without changing permanently yet */

    char path[64];
    memcpy(path, "/tmp/mc_unix_06_XXXXXX", 23);
    /* Use unique name via mkstemp then unlink so O_EXCL creat works */
    int tmp = mkstemp(path);
    assert(tmp >= 0);
    assert(close(tmp) == 0);
    assert(unlink(path) == 0);

    mode_t got = creat_with_umask(path, 0666, 0022);
    assert(got == 0644);

    /* Confirm process umask restored to prior value */
    mode_t now = umask(0);
    umask(now);
    assert(now == saved);

    unlink(path);
    puts("06-01 OK");
    return 0;
}
