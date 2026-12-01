/*
 * Lab 09-02 — encode params sketch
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

typedef struct { int width; int height; int bitrate; const char *codec; } enc_t;
int validate_enc(const enc_t *e) {
    if (!e || !e->codec) return -1;
    if (e->width <= 0 || e->height <= 0 || e->bitrate <= 0) return -1;
    if (e->width % 2 || e->height % 2) return -2; /* yuv420 even dims */
    return 0;
}
int main(void) {
    enc_t ok = {1280, 720, 2000000, "libx264"};
    assert(validate_enc(&ok) == 0);
    enc_t odd = {1281, 720, 1000, "libx264"};
    assert(validate_enc(&odd) == -2);
    enc_t bad = {0, 720, 1000, "libx264"};
    assert(validate_enc(&bad) < 0);
    puts("09-02 OK");
    return 0;
}
