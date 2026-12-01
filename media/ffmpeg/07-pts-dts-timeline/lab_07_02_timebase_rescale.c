/*
 * Lab 07-02 — timebase rescale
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
#include <limits.h>

/* av_rescale_q sketch: a * bq.num/bq.den → cq */
int64_t rescale(int64_t a, int bnum, int bden, int cnum, int cden) {
    /* convert a in b-timebase to c-timebase: a * (bnum/bden) / (cnum/cden) = a * bnum * cden / (bden * cnum) */
    if (bden == 0 || cnum == 0) return INT64_MIN;
    return (a * (int64_t)bnum * (int64_t)cden) / ((int64_t)bden * (int64_t)cnum);
}
int main(void) {
    /* 90000 Hz → seconds (1/1) for 90000 ticks = 1s */
    assert(rescale(90000, 1, 90000, 1, 1) == 1);
    /* 1 second in 1/1000 → 90kHz */
    assert(rescale(1000, 1, 1000, 1, 90000) == 90000);
    puts("07-02 OK");
    return 0;
}
