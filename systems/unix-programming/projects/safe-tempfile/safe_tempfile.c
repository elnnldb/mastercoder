/*
 * safe-tempfile — create a restrictive temp file (O_CLOEXEC, umask, O_NOFOLLOW).
 *
 * Host-testable helper; no setuid. macOS/Linux POSIX.
 */

#include <assert.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#ifndef O_CLOEXEC
#define O_CLOEXEC 0
#endif
#ifndef O_NOFOLLOW
#define O_NOFOLLOW 0
#endif

/*
 * Create an exclusive temp file under /tmp with:
 *   - process umask temporarily 0077
 *   - mode 0600
 *   - O_CLOEXEC | O_NOFOLLOW when available
 * On success: returns fd, writes path into `path` (size path_sz).
 * Caller must close(fd) and unlink(path).
 */
int safe_tempfile_create(char *path, size_t path_sz) {
    if (!path || path_sz < 32) {
        errno = EINVAL;
        return -1;
    }

    /* Unique name via mkstemp template, then recreate with open flags. */
    if (snprintf(path, path_sz, "/tmp/mc_safe_XXXXXX") >= (int)path_sz) {
        errno = ENAMETOOLONG;
        return -1;
    }

    mode_t old = umask(0077);
    int tmp = mkstemp(path);
    if (tmp < 0) {
        umask(old);
        return -1;
    }
    close(tmp);
    if (unlink(path) != 0) {
        umask(old);
        return -1;
    }

    int flags = O_CREAT | O_EXCL | O_RDWR | O_CLOEXEC;
#if O_NOFOLLOW != 0
    flags |= O_NOFOLLOW;
#endif
    int fd = open(path, flags, 0600);
    umask(old);
    if (fd < 0)
        return -1;

    /* Verify permissions and CLOEXEC. */
    struct stat st;
    if (fstat(fd, &st) != 0) {
        int e = errno;
        close(fd);
        unlink(path);
        errno = e;
        return -1;
    }
    if ((st.st_mode & 0777) != 0600) {
        close(fd);
        unlink(path);
        errno = EPERM;
        return -1;
    }
#if O_CLOEXEC != 0
    int fl = fcntl(fd, F_GETFD);
    if (fl < 0 || (fl & FD_CLOEXEC) == 0) {
        /* Best-effort set if open flag was ignored. */
        if (fl >= 0)
            (void)fcntl(fd, F_SETFD, fl | FD_CLOEXEC);
        fl = fcntl(fd, F_GETFD);
        if (fl < 0 || (fl & FD_CLOEXEC) == 0) {
            close(fd);
            unlink(path);
            errno = EINVAL;
            return -1;
        }
    }
#endif
    return fd;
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

int main(void) {
    char path[64];
    int fd = safe_tempfile_create(path, sizeof path);
    assert(fd >= 0);

    const char *msg = "safe-temp-payload";
    assert(write_all(fd, msg, strlen(msg)) == (ssize_t)strlen(msg));
    assert(lseek(fd, 0, SEEK_SET) == 0);

    char buf[64];
    ssize_t n = read(fd, buf, sizeof buf - 1);
    assert(n == (ssize_t)strlen(msg));
    buf[n] = '\0';
    assert(strcmp(buf, msg) == 0);

    struct stat st;
    assert(fstat(fd, &st) == 0);
    assert(S_ISREG(st.st_mode));
    assert((st.st_mode & 0777) == 0600);

#if O_CLOEXEC != 0
    int fl = fcntl(fd, F_GETFD);
    assert(fl >= 0 && (fl & FD_CLOEXEC));
#endif

    /* Reject opening an existing path with O_EXCL (second create must differ). */
    char path2[64];
    int fd2 = safe_tempfile_create(path2, sizeof path2);
    assert(fd2 >= 0);
    assert(strcmp(path, path2) != 0);

    close(fd);
    close(fd2);
    unlink(path);
    unlink(path2);

    /* Tiny path buffer → EINVAL */
    char tiny[8];
    errno = 0;
    assert(safe_tempfile_create(tiny, sizeof tiny) < 0);
    assert(errno == EINVAL || errno == ENAMETOOLONG);

    puts("safe-tempfile OK");
    return 0;
}
