/*
 * Lab 04-01 — ISO BMFF box header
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

/* ISO BMFF box: size(4) + type(4); size==1 => largesize follows (sketch: reject). */
typedef struct { uint32_t size; char type[5]; } box_hdr_t;
uint32_t be32(const uint8_t *p) {
    return ((uint32_t)p[0]<<24)|((uint32_t)p[1]<<16)|((uint32_t)p[2]<<8)|p[3];
}
int parse_box_hdr(const uint8_t *p, size_t n, box_hdr_t *o) {
    if (n < 8) return -1;
    o->size = be32(p);
    if (o->size == 1 || o->size == 0) return -2; /* need largesize / to-EOF — sketch reject */
    if (o->size < 8) return -1;
    memcpy(o->type, p+4, 4); o->type[4]=0;
    return 0;
}
int main(void) {
    uint8_t ftyp[] = {0x00,0x00,0x00,0x18, 'f','t','y','p'};
    box_hdr_t h;
    assert(parse_box_hdr(ftyp, sizeof ftyp, &h) == 0);
    assert(h.size == 24 && strcmp(h.type, "ftyp")==0);
    uint8_t big[] = {0x00,0x00,0x00,0x01, 'm','d','a','t'};
    assert(parse_box_hdr(big, sizeof big, &h) == -2);
    puts("04-01 OK");
    return 0;
}
