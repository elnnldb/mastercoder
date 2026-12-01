/*
 * Lab 04-02 — file-backed mmap R/W
 *
 * WHY: File mmap maps bytes without explicit read/write syscalls. Useful for
 * shared stores and random access; remember msync/munmap and size.
 *
 * WORKED EXAMPLE: write pattern via mmap; remap and verify.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <unistd.h>

int file_mmap_roundtrip(void) {
    char dir[] = "/tmp/sysprog_mm_XXXXXX";
    assert(mkdtemp(dir) != NULL);
    char path[256];
    snprintf(path, sizeof path, "%s/blob", dir);
    int fd = open(path, O_RDWR | O_CREAT | O_TRUNC, 0600);
    assert(fd >= 0);
    assert(ftruncate(fd, 64) == 0);

    char *p = mmap(NULL, 64, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
    assert(p != MAP_FAILED);
    memcpy(p, "mmap-ok", 7);
    assert(msync(p, 64, MS_SYNC) == 0);
    munmap(p, 64);
    close(fd);

    fd = open(path, O_RDONLY);
    assert(fd >= 0);
    p = mmap(NULL, 64, PROT_READ, MAP_SHARED, fd, 0);
    assert(p != MAP_FAILED);
    assert(memcmp(p, "mmap-ok", 7) == 0);
    munmap(p, 64);
    close(fd);
    unlink(path);
    rmdir(dir);
    return 0;
}

int main(void) {
    assert(file_mmap_roundtrip() == 0);
    puts("04-02 OK");
    return 0;
}
