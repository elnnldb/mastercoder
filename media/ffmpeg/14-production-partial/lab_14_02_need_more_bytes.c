/*
 * Lab 14-02 — need-more-data signal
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

typedef enum { PARSE_OK, PARSE_NEED_MORE, PARSE_ERR } st_t;
st_t parse_box_partial(const uint8_t *p, size_t n, uint32_t *size_out) {
    if (n < 8) return PARSE_NEED_MORE;
    uint32_t sz = ((uint32_t)p[0]<<24)|((uint32_t)p[1]<<16)|((uint32_t)p[2]<<8)|p[3];
    if (sz < 8) return PARSE_ERR;
    if (n < sz) return PARSE_NEED_MORE;
    if (size_out) *size_out = sz;
    return PARSE_OK;
}
int main(void) {
    uint8_t b[] = {0,0,0,0x10, 'f','t','y','p', 1,2,3,4,5,6,7,8};
    uint32_t sz=0;
    assert(parse_box_partial(b, 4, &sz) == PARSE_NEED_MORE);
    assert(parse_box_partial(b, 8, &sz) == PARSE_NEED_MORE);
    assert(parse_box_partial(b, 16, &sz) == PARSE_OK && sz == 16);
    puts("14-02 OK");
    return 0;
}
