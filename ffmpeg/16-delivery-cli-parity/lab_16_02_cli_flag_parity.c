/*
 * Lab 16-02 — CLI flag parity checklist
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

/* Checklist: flags our probe CLI should accept to mirror ffprobe-ish mental model. */
int flag_known(const char *f) {
    static const char *flags[] = {"-show_format","-show_streams","-print_format","-v", NULL};
    for (int i=0; flags[i]; i++) if (strcmp(flags[i], f)==0) return 1;
    return 0;
}
int main(void) {
    assert(flag_known("-show_format"));
    assert(flag_known("-show_streams"));
    assert(!flag_known("-hack"));
    puts("16-02 OK");
    return 0;
}
