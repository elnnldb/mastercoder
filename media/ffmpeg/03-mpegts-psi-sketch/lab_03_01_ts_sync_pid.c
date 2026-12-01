/*
 * Lab 03-01 — TS sync + PID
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

/* MPEG-TS 188-byte packet: sync 0x47, PID in bytes 1-2. */
int ts_pid(const uint8_t *p, size_t n, uint16_t *pid) {
    if (n < 4 || p[0] != 0x47) return -1;
    *pid = (uint16_t)(((p[1] & 0x1f) << 8) | p[2]);
    return 0;
}
int main(void) {
    uint8_t pkt[188]; memset(pkt, 0xFF, sizeof pkt);
    pkt[0]=0x47; pkt[1]=0x40; pkt[2]=0x00; /* PID 0 (PAT), PUSI */
    uint16_t pid=0xffff;
    assert(ts_pid(pkt, sizeof pkt, &pid) == 0 && pid == 0);
    pkt[1]=0x01; pkt[2]=0x00; /* PID 0x100 */
    assert(ts_pid(pkt, sizeof pkt, &pid) == 0 && pid == 0x100);
    pkt[0]=0x00; assert(ts_pid(pkt, sizeof pkt, &pid) != 0);
    puts("03-01 OK");
    return 0;
}
