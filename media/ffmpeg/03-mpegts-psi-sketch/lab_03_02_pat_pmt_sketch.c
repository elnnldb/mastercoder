/*
 * Lab 03-02 — PAT/PMT sketch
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

/* Toy PAT: after pointer_field, table_id=0x00, program_number + PMT PID. */
typedef struct { uint16_t program_number; uint16_t pmt_pid; } pat_prog_t;
int parse_pat_prog(const uint8_t *p, size_t n, pat_prog_t *o) {
    if (n < 4) return -1;
    o->program_number = (uint16_t)((p[0]<<8)|p[1]);
    o->pmt_pid = (uint16_t)(((p[2]&0x1f)<<8)|p[3]);
    return 0;
}
int main(void) {
    uint8_t row[] = {0x00,0x01, 0xe0,0x64}; /* prog 1, PMT PID 0x64 */
    pat_prog_t pr;
    assert(parse_pat_prog(row, sizeof row, &pr) == 0);
    assert(pr.program_number == 1 && pr.pmt_pid == 0x64);
    puts("03-02 OK");
    return 0;
}
