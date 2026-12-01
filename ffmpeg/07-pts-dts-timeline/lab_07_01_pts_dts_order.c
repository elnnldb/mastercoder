/*
 * Lab 07-01 — PTS vs DTS order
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

/* DTS increases in decode order; PTS may reorder but PTS >= DTS per sample (non-neg CTTS). */
int dts_monotonic(const int64_t *dts, size_t n) {
    for (size_t i = 1; i < n; i++)
        if (dts[i] < dts[i-1]) return 0;
    return 1;
}
int pts_ge_dts(const int64_t *pts, const int64_t *dts, size_t n) {
    for (size_t i = 0; i < n; i++)
        if (pts[i] < dts[i]) return 0;
    return 1;
}
int pts_strictly_increasing(const int64_t *pts, size_t n) {
    for (size_t i = 1; i < n; i++)
        if (pts[i] <= pts[i-1]) return 0;
    return 1;
}
int main(void) {
    int64_t dts[] = {0, 1, 2, 3};
    /* Decode-order samples with reorder: PTS dips but stays >= DTS. */
    int64_t pts[] = {0, 3, 2, 4};
    assert(dts_monotonic(dts, 4));
    assert(pts_ge_dts(pts, dts, 4));
    assert(!pts_strictly_increasing(pts, 4));
    int64_t bad[] = {0, 2, 1};
    assert(!dts_monotonic(bad, 3));
    puts("07-01 OK");
    return 0;
}
