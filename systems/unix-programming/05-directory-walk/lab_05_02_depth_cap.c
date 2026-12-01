/*
 * Lab 05-02 — depth / count capped walk
 *
 * WHY: Unbounded recursion blows the stack and hangs on cyclic mounts.
 * Cap depth and total visits.
 *
 * FAILURE MODES:
 *   - depth_exceeded: refuse to descend further
 *   - visit_cap: stop after N nodes
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

static int skip_name(const char *n) {
    return strcmp(n, ".") == 0 || strcmp(n, "..") == 0;
}

typedef struct {
    int max_depth;
    int max_visits;
    int visits;
    int depth_hits;
} walk_limits_t;

static int walk_rec(const char *path, int depth, walk_limits_t *lim) {
    if (depth > lim->max_depth) {
        lim->depth_hits++;
        return 0; /* FAILURE: depth_exceeded — skip subtree */
    }
    if (lim->visits >= lim->max_visits) {
        errno = E2BIG;
        return -1; /* FAILURE: visit_cap */
    }
    lim->visits++;

    struct stat st;
    if (lstat(path, &st) != 0)
        return -1;
    if (!S_ISDIR(st.st_mode))
        return 0;

    DIR *d = opendir(path);
    if (!d)
        return -1;
    struct dirent *de;
    errno = 0;
    while ((de = readdir(d)) != NULL) {
        if (skip_name(de->d_name))
            continue;
        char child[512];
        int n = snprintf(child, sizeof child, "%s/%s", path, de->d_name);
        if (n < 0 || (size_t)n >= sizeof child) {
            closedir(d);
            errno = ENAMETOOLONG;
            return -1;
        }
        if (walk_rec(child, depth + 1, lim) != 0) {
            closedir(d);
            return -1;
        }
    }
    if (errno != 0) {
        int saved = errno;
        closedir(d);
        errno = saved;
        return -1;
    }
    closedir(d);
    return 0;
}

static void touch(const char *path) {
    int fd = open(path, O_CREAT | O_WRONLY | O_TRUNC, 0600);
    assert(fd >= 0);
    assert(close(fd) == 0);
}

int main(void) {
    char root[64];
    snprintf(root, sizeof root, "/tmp/mc_unix_05b_XXXXXX");
    assert(mkdtemp(root) != NULL);

    char L1[96], L2[128], leaf[160];
    snprintf(L1, sizeof L1, "%s/d1", root);
    snprintf(L2, sizeof L2, "%s/d1/d2", root);
    snprintf(leaf, sizeof leaf, "%s/d1/d2/f.txt", root);
    assert(mkdir(L1, 0700) == 0);
    assert(mkdir(L2, 0700) == 0);
    touch(leaf);

    walk_limits_t lim = {.max_depth = 1, .max_visits = 32, .visits = 0, .depth_hits = 0};
    assert(walk_rec(root, 0, &lim) == 0);
    assert(lim.depth_hits >= 1); /* d2 or deeper skipped */
    assert(lim.visits >= 2);     /* root + d1 at least */

    walk_limits_t lim2 = {.max_depth = 8, .max_visits = 2, .visits = 0, .depth_hits = 0};
    errno = 0;
    assert(walk_rec(root, 0, &lim2) == -1);
    assert(errno == E2BIG);

    unlink(leaf);
    rmdir(L2);
    rmdir(L1);
    rmdir(root);
    puts("05-02 OK");
    return 0;
}
