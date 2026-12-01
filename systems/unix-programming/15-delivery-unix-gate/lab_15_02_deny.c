/*
 * Lab 15-02 — deny reason for failing Unix gates
 *
 * WHY: Operators need a named failing skill, not a boolean. Map checklist
 * bits to stable deny strings; verify with real probes + forced failures.
 *
 * FAILURE MODES:
 *   - silent_fail: returning ok when a gate is false
 *   - wrong_priority: report first failing gate only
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

static const char *deny(const unix_skills_t *s) {
    if (!s->cloexec)
        return "need-cloexec";
    if (!s->umask_sane)
        return "need-umask";
    if (!s->nofile)
        return "need-nofile";
    if (!s->partial_io)
        return "need-partial-io";
    return "ok";
}

static ssize_t write_all(int fd, const void *buf, size_t len) {
    const char *p = buf;
    size_t left = len;
    while (left > 0) {
        ssize_t n = write(fd, p, left);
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

static unix_skills_t probe_all(void) {
    unix_skills_t s = {0, 0, 0, 0};

    char path[64];
    memcpy(path, "/tmp/mc_unix_15d_XXXXXX", 24);
    int fd = mkstemp(path);
    if (fd >= 0) {
        int fl = fcntl(fd, F_GETFD);
        if (fl >= 0 && fcntl(fd, F_SETFD, fl | FD_CLOEXEC) == 0) {
            int g = fcntl(fd, F_GETFD);
            s.cloexec = (g >= 0 && (g & FD_CLOEXEC));
        }
        const char *msg = "deny-probe";
        s.partial_io = (write_all(fd, msg, strlen(msg)) == (ssize_t)strlen(msg));
        close(fd);
        unlink(path);
    }

    mode_t old = umask(0077);
    memcpy(path, "/tmp/mc_unix_15e_XXXXXX", 24);
    int t = mkstemp(path);
    if (t >= 0) {
        close(t);
        unlink(path);
    }
    fd = open(path, O_CREAT | O_EXCL | O_WRONLY, 0666);
    umask(old);
    if (fd >= 0) {
        close(fd);
        struct stat st;
        if (stat(path, &st) == 0)
            s.umask_sane = ((st.st_mode & 0777) == 0600);
        unlink(path);
    }

    struct rlimit rl;
    if (getrlimit(RLIMIT_NOFILE, &rl) == 0)
        s.nofile = (rl.rlim_cur > 0);

    return s;
}

int main(void) {
    unix_skills_t live = probe_all();
    assert(strcmp(deny(&live), "ok") == 0);

    unix_skills_t s = {.cloexec = 0, .umask_sane = 1, .nofile = 1, .partial_io = 1};
    assert(strcmp(deny(&s), "need-cloexec") == 0);

    s.cloexec = 1;
    s.umask_sane = 0;
    assert(strcmp(deny(&s), "need-umask") == 0);

    s.umask_sane = 1;
    s.nofile = 0;
    assert(strcmp(deny(&s), "need-nofile") == 0);

    s.nofile = 1;
    s.partial_io = 0;
    assert(strcmp(deny(&s), "need-partial-io") == 0);

    s.partial_io = 1;
    assert(strcmp(deny(&s), "ok") == 0);

    puts("15-02 OK");
    return 0;
}
