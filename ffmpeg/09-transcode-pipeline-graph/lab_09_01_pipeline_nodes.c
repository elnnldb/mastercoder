/*
 * Lab 09-01 — transcode node graph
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

typedef enum { N_DEMUX, N_DECODE, N_FILTER, N_ENCODE, N_MUX } node_t;
int valid_edge(node_t a, node_t b) {
    if (a == N_DEMUX && b == N_DECODE) return 1;
    if (a == N_DECODE && (b == N_FILTER || b == N_ENCODE)) return 1;
    if (a == N_FILTER && b == N_ENCODE) return 1;
    if (a == N_ENCODE && b == N_MUX) return 1;
    return 0;
}
int main(void) {
    assert(valid_edge(N_DEMUX, N_DECODE));
    assert(valid_edge(N_DECODE, N_FILTER));
    assert(valid_edge(N_ENCODE, N_MUX));
    assert(!valid_edge(N_MUX, N_DEMUX));
    puts("09-01 OK");
    return 0;
}
