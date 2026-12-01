/*
 * Lab 01-02 — no use after close
 *
 * WHY: After close, the FD number is free for reuse. Tracking live FDs in a
 * flag table prevents use-after-close and double-close bugs.
 *
 * FAILURE MODES:
 *   - double_close: second close may hit a reused FD (EBADF or worse)
 *   - use_after_close: read/write on closed slot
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

enum { FD_TABLE_CAP = 64 };

typedef struct {
    int live[FD_TABLE_CAP];
} fd_table_t;

static void table_init(fd_table_t *t) {
    memset(t->live, 0, sizeof t->live);
}

static int table_mark(fd_table_t *t, int fd) {
    if (fd < 0 || fd >= FD_TABLE_CAP)
        return -1; /* FAILURE: fd_out_of_table */
    t->live[fd] = 1;
    return 0;
}

static int table_clear(fd_table_t *t, int fd) {
    if (fd < 0 || fd >= FD_TABLE_CAP || !t->live[fd])
        return -1; /* FAILURE: double_close_detected */
    t->live[fd] = 0;
    return 0;
}

static int table_is_live(const fd_table_t *t, int fd) {
    if (fd < 0 || fd >= FD_TABLE_CAP)
        return 0;
    return t->live[fd];
}

static int open_tracked(fd_table_t *t, const char *path, int flags) {
    int fd = open(path, flags);
    if (fd < 0)
        return -1;
    if (table_mark(t, fd) != 0) {
        close(fd);
        return -1;
    }
    return fd;
}

static int close_tracked(fd_table_t *t, int fd) {
    if (!table_is_live(t, fd))
        return -1; /* refuse double-close via flag table */
    if (close(fd) != 0)
        return -1;
    return table_clear(t, fd);
}

int main(void) {
    fd_table_t tab;
    table_init(&tab);

    char path[64];
    memcpy(path, "/tmp/mc_unix_01b_XXXXXX", 24);
    int raw = mkstemp(path);
    assert(raw >= 0);
    assert(close(raw) == 0);

    int fd = open_tracked(&tab, path, O_RDWR);
    assert(fd >= 0);
    assert(table_is_live(&tab, fd));

    const char *msg = "lifecycle";
    assert(write(fd, msg, strlen(msg)) == (ssize_t)strlen(msg));

    assert(close_tracked(&tab, fd) == 0);
    assert(!table_is_live(&tab, fd));

    /* FAILURE: double_close_detected */
    assert(close_tracked(&tab, fd) == -1);

    /* Kernel also rejects ops on closed FD with EBADF (if not reused). */
    errno = 0;
    char buf[8];
    assert(read(fd, buf, sizeof buf) < 0);
    assert(errno == EBADF);

    /* open/close/stat lifecycle: file still exists after FD closed */
    struct stat st;
    assert(stat(path, &st) == 0);
    assert(st.st_size == (off_t)strlen(msg));

    unlink(path);
    puts("01-02 OK");
    return 0;
}
