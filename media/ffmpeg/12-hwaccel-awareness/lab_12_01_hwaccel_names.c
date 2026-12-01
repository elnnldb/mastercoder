/*
 * Lab 12-01 — hwaccel name catalog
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

int known_hwaccel(const char *n) {
    static const char *names[] = {"videotoolbox","cuda","vaapi","qsv","d3d11va","none", NULL};
    for (int i = 0; names[i]; i++) if (strcmp(names[i], n)==0) return 1;
    return 0;
}
int main(void) {
    assert(known_hwaccel("videotoolbox"));
    assert(known_hwaccel("cuda"));
    assert(!known_hwaccel("magicgpu"));
    puts("12-01 OK");
    return 0;
}
