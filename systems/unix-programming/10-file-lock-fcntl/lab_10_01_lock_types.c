/*
 * Lab 10-01 — fcntl lock types (F_RDLCK / F_WRLCK / F_UNLCK)
 *
 * WHY: Advisory record locks distinguish shared read locks from exclusive
 * write locks. F_SETLK is non-blocking; conflict returns -1/EAGAIN|EACCES.
 *
 * FAILURE MODES:
 *   - invalid_lock_type: unknown l_type
 *   - wr_vs_wr_conflict: exclusive vs exclusive (cross-process)
 *
 * Note: POSIX locks are per-process; two FDs in the SAME process do not
 * conflict. This lab acquires locks via F_SETLK and forks to show conflict.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/wait.h>
#include <unistd.h>

static int valid_lk(short t) {
    return t == F_RDLCK || t == F_WRLCK || t == F_UNLCK;
}

static int lock_whole(int fd, short type) {
    struct flock fl;
    memset(&fl, 0, sizeof fl);
    fl.l_type = type;
    fl.l_whence = SEEK_SET;
    fl.l_start = 0;
    fl.l_len = 0; /* whole file */
    if (fcntl(fd, F_SETLK, &fl) != 0)
        return -1;
    return 0;
}

int main(void) {
    assert(valid_lk(F_RDLCK));
    assert(valid_lk(F_WRLCK));
    assert(valid_lk(F_UNLCK));
    assert(!valid_lk((short)9));

    char path[64];
    memcpy(path, "/tmp/mc_unix_10_XXXXXX", 23);
    int fd = mkstemp(path);
    assert(fd >= 0);
    assert(write(fd, "LOCK", 4) == 4);

    assert(lock_whole(fd, F_WRLCK) == 0);

    /* Same process, second FD: POSIX allows — no conflict. */
    int fd2 = open(path, O_RDWR);
    assert(fd2 >= 0);
    assert(lock_whole(fd2, F_WRLCK) == 0); /* host: same-process ownership */

    /* Cross-process conflict via fork */
    pid_t pid = fork();
    assert(pid >= 0);
    if (pid == 0) {
        int cfd = open(path, O_RDWR);
        if (cfd < 0)
            _exit(2);
        int rc = lock_whole(cfd, F_WRLCK);
        int err = errno;
        close(cfd);
        if (rc == 0)
            _exit(0); /* unexpected success */
        if (err == EACCES || err == EAGAIN)
            _exit(1); /* expected conflict */
        _exit(3);
    }
    int status = 0;
    assert(waitpid(pid, &status, 0) == pid);
    assert(WIFEXITED(status) && WEXITSTATUS(status) == 1);

    assert(lock_whole(fd, F_UNLCK) == 0);
    close(fd2);
    close(fd);
    unlink(path);
    puts("10-01 OK");
    return 0;
}
