#ifndef MASTERCODER_SIM_NFC_H
#define MASTERCODER_SIM_NFC_H
#include <stddef.h>
#include <stdint.h>

#define SIM_NFC_MAX 256

void sim_nfc_reset(void);
void sim_nfc_load_rx(const uint8_t *data, size_t n);
size_t sim_nfc_rx_len(void);
const uint8_t *sim_nfc_rx(void);
size_t sim_nfc_tx_capture(uint8_t *out, size_t max);
int sim_nfc_apdu_exchange(const uint8_t *cmd, size_t cmd_n, uint8_t *rsp, size_t rsp_max, size_t *rsp_n);

#endif
