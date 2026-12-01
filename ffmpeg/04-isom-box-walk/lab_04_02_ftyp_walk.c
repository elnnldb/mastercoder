/*
 * Lab 04-02 — ftyp brand walk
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

/* ftyp: major_brand (4) + minor_version (4) + compatible_brands[] */
int ftyp_has_brand(const uint8_t *body, size_t n, const char brand[4]) {
    if (n < 8) return 0;
    if (memcmp(body, brand, 4) == 0) return 1; /* major */
    for (size_t i = 8; i + 4 <= n; i += 4)
        if (memcmp(body + i, brand, 4) == 0) return 1;
    return 0;
}
int main(void) {
    /* isom + 0 + avc1 + mp41 */
    uint8_t body[] = {'i','s','o','m', 0,0,0,0, 'a','v','c','1', 'm','p','4','1'};
    assert(ftyp_has_brand(body, sizeof body, "isom"));
    assert(ftyp_has_brand(body, sizeof body, "avc1"));
    assert(!ftyp_has_brand(body, sizeof body, "qt  "));
    puts("04-02 OK");
    return 0;
}
