/*
 * Lab 05-01 — directory walk, skip . and ..
 *
 * WHY: readdir returns . and ..; recursing into them loops forever. Walkers
 * must skip them and bound entry counts.
 *
 * FAILURE MODES:
 *   - recurse_dots: infinite walk via ..
 *   - count_uncapped: runaway entry enumeration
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

enum { ENTRY_CAP = 256 };

static int count_entries(const char *dirpath, int *out_count) {
    DIR *d = opendir(dirpath);
    if (!d)
        return -1;
    int n = 0;
    errno = 0;
    struct dirent *de;
    while ((de = readdir(d)) != NULL) {
        if (skip_name(de->d_name))
            continue;
        if (++n > ENTRY_CAP) {
            closedir(d);
            errno = E2BIG;
            return -1; /* FAILURE: count_uncapped */
        }
    }
    if (errno != 0) {
        int saved = errno;
        closedir(d);
        errno = saved;
        return -1;
    }
    closedir(d);
    *out_count = n;
    return 0;
}

int main(void) {
    assert(skip_name("."));
    assert(skip_name(".."));
    assert(!skip_name("src"));

    char root[64];
    snprintf(root, sizeof root, "/tmp/mc_unix_05_XXXXXX");
    assert(mkdtemp(root) != NULL);

    const char *names[] = {"a.txt", "b.txt", "c.dat"};
    for (int i = 0; i < 3; i++) {
        char p[96];
        snprintf(p, sizeof p, "%s/%s", root, names[i]);
        int fd = open(p, O_CREAT | O_WRONLY | O_TRUNC, 0600);
        assert(fd >= 0);
        assert(close(fd) == 0);
    }

    int count = -1;
    assert(count_entries(root, &count) == 0);
    assert(count == 3); /* . and .. skipped */

    for (int i = 0; i < 3; i++) {
        char p[96];
        snprintf(p, sizeof p, "%s/%s", root, names[i]);
        unlink(p);
    }
    rmdir(root);
    puts("05-01 OK");
    return 0;
}
