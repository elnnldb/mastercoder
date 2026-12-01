/*
 * Lab 08-02 — mp4toannexb sketch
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

/* Convert one length-prefixed NAL to Annex-B (4-byte start code). */
int mp4_to_annexb(const uint8_t *in, size_t nin, uint8_t *out, size_t nout, size_t *written) {
    if (nin < 4) return -1;
    uint32_t L = ((uint32_t)in[0]<<24)|((uint32_t)in[1]<<16)|((uint32_t)in[2]<<8)|in[3];
    if (4 + L > nin) return -1;
    if (nout < 4 + L) return -2;
    out[0]=0; out[1]=0; out[2]=0; out[3]=1;
    memcpy(out+4, in+4, L);
    if (written) *written = 4 + L;
    return 0;
}
int main(void) {
    uint8_t in[] = {0,0,0,2, 0x65,0x88};
    uint8_t out[16]; size_t w=0;
    assert(mp4_to_annexb(in, sizeof in, out, sizeof out, &w) == 0);
    assert(w == 6 && out[0]==0 && out[3]==1 && out[4]==0x65);
    puts("08-02 OK");
    return 0;
}
