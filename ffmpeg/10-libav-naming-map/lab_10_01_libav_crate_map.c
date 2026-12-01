/*
 * Lab 10-01 — libav* naming map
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

const char *libav_for(const char *concern) {
    if (!concern) return NULL;
    if (strcmp(concern, "containers")==0) return "libavformat";
    if (strcmp(concern, "codecs")==0) return "libavcodec";
    if (strcmp(concern, "filters")==0) return "libavfilter";
    if (strcmp(concern, "rescale")==0) return "libavutil";
    if (strcmp(concern, "resample")==0) return "libswresample";
    if (strcmp(concern, "scale")==0) return "libswscale";
    return NULL;
}
int main(void) {
    assert(strcmp(libav_for("containers"), "libavformat") == 0);
    assert(strcmp(libav_for("codecs"), "libavcodec") == 0);
    assert(strcmp(libav_for("filters"), "libavfilter") == 0);
    assert(!libav_for("gui"));
    puts("10-01 OK");
    return 0;
}
