#ifndef MASTERCODER_SIM_BLE_H
#define MASTERCODER_SIM_BLE_H
#include <stddef.h>
#include <stdint.h>

#define SIM_BLE_ADV_MAX 64
#define SIM_BLE_ATTR_MAX 16

typedef struct {
    uint16_t handle;
    uint16_t uuid16;
    uint8_t perms; /* bit0=read bit1=write */
    uint8_t value[20];
    uint8_t value_len;
} sim_ble_attr_t;

void sim_ble_reset(void);
void sim_ble_load_adv(const uint8_t *pdu, size_t n);
size_t sim_ble_adv_len(void);
const uint8_t *sim_ble_adv(void);
int sim_ble_attr_add(uint16_t handle, uint16_t uuid16, uint8_t perms, const uint8_t *v, uint8_t n);
const sim_ble_attr_t *sim_ble_attr_find(uint16_t handle);
int sim_ble_att_read(uint16_t handle, uint8_t *out, size_t max, size_t *n);

#endif
