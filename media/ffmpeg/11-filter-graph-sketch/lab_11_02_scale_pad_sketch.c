/*
 * Lab 11-02 — scale/pad sketch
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

typedef struct { int w, h; } dim_t;
int scale_fit(dim_t in, dim_t box, dim_t *out) {
    if (in.w <= 0 || in.h <= 0 || box.w <= 0 || box.h <= 0) return -1;
    double sx = (double)box.w / in.w, sy = (double)box.h / in.h;
    double s = sx < sy ? sx : sy;
    out->w = (int)(in.w * s);
    out->h = (int)(in.h * s);
    if (out->w % 2) out->w--;
    if (out->h % 2) out->h--;
    return 0;
}
int main(void) {
    dim_t o;
    assert(scale_fit((dim_t){1920,1080}, (dim_t){1280,720}, &o) == 0);
    assert(o.w == 1280 && o.h == 720);
    puts("11-02 OK");
    return 0;
}
