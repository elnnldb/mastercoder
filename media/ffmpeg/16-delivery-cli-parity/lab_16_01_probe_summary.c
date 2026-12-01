/*
 * Lab 16-01 — probe summary struct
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

typedef struct {
    const char *format;
    const char *vcodec;
    const char *acodec;
    int64_t duration_ms;
} probe_t;
int probe_valid(const probe_t *p) {
    return p && p->format && p->vcodec && p->duration_ms >= 0;
}
int main(void) {
    probe_t p = {"mp4", "h264", "aac", 60000};
    assert(probe_valid(&p));
    probe_t bad = {NULL, "h264", "aac", 0};
    assert(!probe_valid(&bad));
    puts("16-01 OK");
    return 0;
}
