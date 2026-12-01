/*
 * Lab 07-01 — hardlink same inode
 *
 * WHY: link(2) creates another directory entry for the same inode. st_ino and
 * st_nlink prove identity; unlinking one name leaves the other. Content written
 * via one path is visible through the other (shared OFD/data).
 *
 * FAILURE MODES:
 *   - cross_device: link across filesystems → EXDEV
 *   - unlink_both: removing all names frees the inode
 *   - link_exists: link to an existing path → EEXIST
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

static int same_inode(const char *a, const char *b) {
    struct stat sa, sb;
    if (stat(a, &sa) != 0 || stat(b, &sb) != 0)
        return -1;
    return (sa.st_ino == sb.st_ino && sa.st_dev == sb.st_dev) ? 1 : 0;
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
    char path[64], linkpath[80], other[80];
    memcpy(path, "/tmp/mc_unix_07_XXXXXX", 23);
    int fd = mkstemp(path);
    assert(fd >= 0);
    const char *payload = "hardlink-shared-bytes";
    assert(write_all(fd, payload, strlen(payload)) == (ssize_t)strlen(payload));
    assert(close(fd) == 0);

    snprintf(linkpath, sizeof linkpath, "%s.lnk", path);
    unlink(linkpath); /* ignore ENOENT */
    assert(link(path, linkpath) == 0);
    assert(same_inode(path, linkpath) == 1);

    struct stat st;
    assert(stat(path, &st) == 0);
    assert(st.st_nlink >= 2);
    assert(S_ISREG(st.st_mode));

    /* Read via second name */
    int rfd = open(linkpath, O_RDONLY);
    assert(rfd >= 0);
    char buf[64];
    ssize_t n = read(rfd, buf, sizeof buf - 1);
    assert(n == (ssize_t)strlen(payload));
    buf[n] = '\0';
    assert(strcmp(buf, payload) == 0);
    assert(close(rfd) == 0);

    /* FAILURE: link_exists */
    errno = 0;
    assert(link(path, linkpath) != 0);
    assert(errno == EEXIST);

    /* Distinct temp file is a different inode */
    memcpy(other, "/tmp/mc_unix_07o_XXXXXX", 24);
    int ofd = mkstemp(other);
    assert(ofd >= 0);
    close(ofd);
    assert(same_inode(path, other) == 0);

    /* Remove original name; linkpath still resolves */
    assert(unlink(path) == 0);
    assert(stat(linkpath, &st) == 0);
    assert(st.st_size == (off_t)strlen(payload));
    assert(st.st_nlink == 1);

    assert(unlink(linkpath) == 0);
    errno = 0;
    assert(stat(linkpath, &st) != 0 && errno == ENOENT);
    unlink(other);

    puts("07-01 OK");
    return 0;
}
