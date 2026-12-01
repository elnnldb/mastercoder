#ifndef MASTERCODER_SIM_WIFI_H
#define MASTERCODER_SIM_WIFI_H
#include <stddef.h>
#include <stdint.h>

#define SIM_WIFI_FRAME_MAX 256

void sim_wifi_reset(void);
void sim_wifi_load_frame(const uint8_t *f, size_t n);
size_t sim_wifi_frame_len(void);
const uint8_t *sim_wifi_frame(void);

#endif
