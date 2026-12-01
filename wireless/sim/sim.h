#ifndef MASTERCODER_WIRELESS_SIM_H
#define MASTERCODER_WIRELESS_SIM_H

#include "rf.h"
#include "nfc.h"
#include "ble.h"
#include "wifi.h"

static inline void sim_reset_all(void) {
    sim_rf_reset();
    sim_nfc_reset();
    sim_ble_reset();
    sim_wifi_reset();
}

#endif
