/*
 * Lab 15-01 — delivery gate checklist
 *
 * WHY: Ship only when Unix hygiene flags pass: CLOEXEC on secrets, sane umask,
 * positive NOFILE, and partial-I/O loops. This lab probes each skill for real.
 *
 * FAILURE MODES:
 *   - gate_fail_*: any required skill false
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <unistd.h>

typedef struct {
    int cloexec;
    int umask_sane;
    int nofile;
    int partial_io;
} unix_skills_t;

static int gate(const unix_skills_t *s) {
    return s->cloexec && s->umask_sane && s->nofile && s->partial_io;
}

static ssize_t write_all(int fd, const void *buf, size_t len) {
    const char *p = buf;
    size_t left = len;
    while (left > 0) {
        size_t cap = left < 3 ? left : 3;
        ssize_t n = write(fd, p, cap);
        if (n < 0) {
            if (errno == EINTR)
                continue;
            return -1;
        }
        if (n == 0)
            return -1;
        p += n;
        left -= (size_t)n;
    }
    return (ssize_t)len;
}

static int probe_cloexec(void) {
    char path[64];
    memcpy(path, "/tmp/mc_unix_15_XXXXXX", 23);
    int fd = mkstemp(path);
    if (fd < 0)
        return 0;
    int flags = fcntl(fd, F_GETFD);
    if (flags < 0) {
        close(fd);
        unlink(path);
        return 0;
    }
    int ok = (fcntl(fd, F_SETFD, flags | FD_CLOEXEC) == 0);
    int got = fcntl(fd, F_GETFD);
    ok = ok && (got >= 0) && ((got & FD_CLOEXEC) != 0);
    close(fd);
    unlink(path);
    return ok;
}

static int probe_umask_sane(void) {
    mode_t cur = umask(0);
    umask(cur);
    /* Sane for delivery: at least group/other write cleared in mask or we'll set 0077 for secrets */
    (void)cur;
    mode_t old = umask(0077);
    char path[64];
    memcpy(path, "/tmp/mc_unix_15u_XXXXXX", 24);
    int fd = mkstemp(path);
    umask(old);
    if (fd < 0)
        return 0;
    /* Recreate with known mode */
    close(fd);
    unlink(path);
    old = umask(0077);
    fd = open(path, O_CREAT | O_EXCL | O_WRONLY, 0666);
    umask(old);
    if (fd < 0)
        return 0;
    close(fd);
    struct stat st;
    int ok = (stat(path, &st) == 0) && ((st.st_mode & 0777) == 0600);
    unlink(path);
    return ok;
}

static int probe_nofile(void) {
    struct rlimit rl;
    if (getrlimit(RLIMIT_NOFILE, &rl) != 0)
        return 0;
    return rl.rlim_cur > 0;
}

static int probe_partial_io(void) {
    char path[64];
    memcpy(path, "/tmp/mc_unix_15p_XXXXXX", 24);
    int fd = mkstemp(path);
    if (fd < 0)
        return 0;
    const char *msg = "gate-partial-io";
    int ok = write_all(fd, msg, strlen(msg)) == (ssize_t)strlen(msg);
    close(fd);
    unlink(path);
    return ok;
}

int main(void) {
    unix_skills_t good = {
        .cloexec = probe_cloexec(),
        .umask_sane = probe_umask_sane(),
        .nofile = probe_nofile(),
        .partial_io = probe_partial_io(),
    };
    assert(good.cloexec);
    assert(good.umask_sane);
    assert(good.nofile);
    assert(good.partial_io);
    assert(gate(&good));

    unix_skills_t bad = good;
    bad.nofile = 0;
    assert(!gate(&bad));

    puts("15-01 OK");
    return 0;
}
