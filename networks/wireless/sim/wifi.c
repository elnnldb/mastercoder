#include "wifi.h"
#include <string.h>

static uint8_t frame[SIM_WIFI_FRAME_MAX];
static size_t frame_n;

void sim_wifi_reset(void) {
    frame_n = 0;
    memset(frame, 0, sizeof frame);
}

void sim_wifi_load_frame(const uint8_t *f, size_t n) {
    if (n > SIM_WIFI_FRAME_MAX) n = SIM_WIFI_FRAME_MAX;
    memcpy(frame, f, n);
    frame_n = n;
}

size_t sim_wifi_frame_len(void) { return frame_n; }
const uint8_t *sim_wifi_frame(void) { return frame; }
