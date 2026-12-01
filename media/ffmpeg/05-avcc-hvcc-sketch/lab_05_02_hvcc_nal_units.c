/*
 * Lab 05-02 — HVCC NAL unit array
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

/* Sketch: count NAL arrays from a toy HVCC-like blob: count byte then that many (type,len). */
int count_nal_entries(const uint8_t *p, size_t n) {
    if (n < 1) return -1;
    int arrays = p[0];
    size_t off = 1;
    int total = 0;
    for (int i = 0; i < arrays; i++) {
        if (off + 3 > n) return -1;
        uint16_t num = (uint16_t)((p[off+1]<<8)|p[off+2]); /* skip nal_type */
        off += 3;
        for (uint16_t j = 0; j < num; j++) {
            if (off + 2 > n) return -1;
            uint16_t L = (uint16_t)((p[off]<<8)|p[off+1]);
            off += 2;
            if (off + L > n) return -1;
            off += L;
            total++;
        }
    }
    return total;
}
int main(void) {
    /* 1 array, type 32, 1 NAL of len 2 */
    uint8_t hv[] = {0x01, 0x20, 0x00,0x01, 0x00,0x02, 0xaa,0xbb};
    assert(count_nal_entries(hv, sizeof hv) == 1);
    assert(count_nal_entries(hv, 4) < 0);
    puts("05-02 OK");
    return 0;
}
