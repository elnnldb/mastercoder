/*
 * Lab 00-02 — container↔codec map
 *
 * WHY: Media pipeline literacy without requiring the ffmpeg binary for core labs.
 * WORKED EXAMPLE: Host-testable bitstream/container sketch in portable C11.
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 * OPTIONAL: If `ffprobe` is installed, compare probe fields with lab_16 summaries.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>

typedef struct { const char *container; const char *typical_v; const char *typical_a; } cmap_t;
static const cmap_t MAP[] = {
    {"mp4", "h264", "aac"},
    {"mkv", "h265", "opus"},
    {"mpegts", "h264", "aac"},
    {"webm", "vp9", "opus"},
};
const cmap_t *lookup_container(const char *c) {
    for (size_t i = 0; i < sizeof MAP / sizeof MAP[0]; i++)
        if (strcmp(MAP[i].container, c) == 0) return &MAP[i];
    return NULL;
}
int main(void) {
    const cmap_t *m = lookup_container("mp4");
    assert(m && strcmp(m->typical_v, "h264") == 0);
    assert(lookup_container("webm")->typical_a[0] == 'o');
    assert(!lookup_container("xyz"));
    puts("00-02 OK");
    return 0;
}
