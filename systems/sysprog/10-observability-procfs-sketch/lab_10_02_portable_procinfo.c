/*
 * Lab 10-02 — portable process info
 *
 * WHY: Prefer getpid/getppid/getcwd over /proc/self entries. On Linux you may also
 * read /proc; on macOS skip missing paths without failing the mental model.
 *
 * WORKED EXAMPLE: fill procinfo_t; optional /proc/self/stat existence check.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>

typedef struct {
    pid_t pid;
    pid_t ppid;
    int has_proc_self; /* 1 if /proc/self exists */
    char cwd[512];
} procinfo_t;

int fill_procinfo(procinfo_t *out) {
    if (!out) return -1;
    memset(out, 0, sizeof *out);
    out->pid = getpid();
    out->ppid = getppid();
    if (!getcwd(out->cwd, sizeof out->cwd)) return -1;
    out->has_proc_self = (access("/proc/self", F_OK) == 0) ? 1 : 0;
    return 0;
}

int main(void) {
    procinfo_t info;
    assert(fill_procinfo(&info) == 0);
    assert(info.pid > 0);
    assert(info.ppid >= 0);
    assert(info.cwd[0] != '\0');
#if defined(__linux__)
    assert(info.has_proc_self == 1);
#else
    /* macOS: typically 0 — still a valid observation */
    (void)info.has_proc_self;
#endif
    puts("10-02 OK");
    return 0;
}
