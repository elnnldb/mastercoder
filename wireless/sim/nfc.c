#include "nfc.h"
#include <string.h>

static uint8_t rx[SIM_NFC_MAX];
static size_t rx_n;
static uint8_t tx[SIM_NFC_MAX];
static size_t tx_n;
static uint8_t selected[16];
static size_t selected_n;

void sim_nfc_reset(void) {
    rx_n = tx_n = selected_n = 0;
    memset(rx, 0, sizeof rx);
    memset(tx, 0, sizeof tx);
    memset(selected, 0, sizeof selected);
}

void sim_nfc_load_rx(const uint8_t *data, size_t n) {
    if (n > SIM_NFC_MAX) n = SIM_NFC_MAX;
    memcpy(rx, data, n);
    rx_n = n;
}

size_t sim_nfc_rx_len(void) { return rx_n; }
const uint8_t *sim_nfc_rx(void) { return rx; }

size_t sim_nfc_tx_capture(uint8_t *out, size_t max) {
    size_t n = tx_n < max ? tx_n : max;
    memcpy(out, tx, n);
    return n;
}

int sim_nfc_apdu_exchange(const uint8_t *cmd, size_t cmd_n, uint8_t *rsp, size_t rsp_max, size_t *rsp_n) {
    if (!cmd || !rsp || !rsp_n || rsp_max < 2) return -1;
    if (cmd_n > SIM_NFC_MAX) cmd_n = SIM_NFC_MAX;
    memcpy(tx, cmd, cmd_n);
    tx_n = cmd_n;
    /* SELECT by AID: 00 A4 04 00 Lc AID */
    if (cmd_n >= 5 && cmd[0] == 0x00 && cmd[1] == 0xA4 && cmd[2] == 0x04) {
        uint8_t lc = cmd[4];
        if (5u + lc <= cmd_n && lc <= sizeof selected) {
            memcpy(selected, cmd + 5, lc);
            selected_n = lc;
            rsp[0] = 0x90; rsp[1] = 0x00;
            *rsp_n = 2;
            return 0;
        }
        rsp[0] = 0x6A; rsp[1] = 0x80; /* wrong length */
        *rsp_n = 2;
        return 0;
    }
    /* GET DATA when selected: 00 CA 00 00 */
    if (selected_n && cmd_n >= 4 && cmd[0] == 0x00 && cmd[1] == 0xCA) {
        if (rsp_max < selected_n + 2) return -1;
        memcpy(rsp, selected, selected_n);
        rsp[selected_n] = 0x90;
        rsp[selected_n + 1] = 0x00;
        *rsp_n = selected_n + 2;
        return 0;
    }
    rsp[0] = 0x6D; rsp[1] = 0x00; /* INS not supported */
    *rsp_n = 2;
    return 0;
}
