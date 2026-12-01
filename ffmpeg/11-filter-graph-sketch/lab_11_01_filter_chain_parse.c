/*
 * Lab 11-01 — filter chain tokens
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

/* Split "scale=1280:720,pad=1280:720:0:0" into count of filters. */
int count_filters(const char *chain) {
    if (!chain || !*chain) return 0;
    int n = 1;
    for (const char *p = chain; *p; p++) if (*p == ',') n++;
    return n;
}
int main(void) {
    assert(count_filters("scale=1280:720") == 1);
    assert(count_filters("scale=1280:720,pad=1280:720:0:0") == 2);
    assert(count_filters("") == 0);
    puts("11-01 OK");
    return 0;
}
