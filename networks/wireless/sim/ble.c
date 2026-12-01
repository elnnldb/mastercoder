#include "ble.h"
#include <string.h>

static uint8_t adv[SIM_BLE_ADV_MAX];
static size_t adv_n;
static sim_ble_attr_t attrs[SIM_BLE_ATTR_MAX];
static int attr_n;

void sim_ble_reset(void) {
    adv_n = 0;
    attr_n = 0;
    memset(adv, 0, sizeof adv);
    memset(attrs, 0, sizeof attrs);
}

void sim_ble_load_adv(const uint8_t *pdu, size_t n) {
    if (n > SIM_BLE_ADV_MAX) n = SIM_BLE_ADV_MAX;
    memcpy(adv, pdu, n);
    adv_n = n;
}

size_t sim_ble_adv_len(void) { return adv_n; }
const uint8_t *sim_ble_adv(void) { return adv; }

int sim_ble_attr_add(uint16_t handle, uint16_t uuid16, uint8_t perms, const uint8_t *v, uint8_t n) {
    if (attr_n >= SIM_BLE_ATTR_MAX) return -1;
    if (n > 20) n = 20;
    attrs[attr_n].handle = handle;
    attrs[attr_n].uuid16 = uuid16;
    attrs[attr_n].perms = perms;
    attrs[attr_n].value_len = n;
    if (v && n) memcpy(attrs[attr_n].value, v, n);
    attr_n++;
    return 0;
}

const sim_ble_attr_t *sim_ble_attr_find(uint16_t handle) {
    for (int i = 0; i < attr_n; i++)
        if (attrs[i].handle == handle) return &attrs[i];
    return NULL;
}

int sim_ble_att_read(uint16_t handle, uint8_t *out, size_t max, size_t *n) {
    const sim_ble_attr_t *a = sim_ble_attr_find(handle);
    if (!a || !(a->perms & 1)) return -1;
    size_t copy = a->value_len < max ? a->value_len : max;
    memcpy(out, a->value, copy);
    *n = copy;
    return 0;
}
