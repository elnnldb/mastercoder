/*
 * Lab 03-02 — ATT/GATT attribute table
 *
 * WHY: Services are handle tables — read path must honor permissions.
 *
 * WORKED EXAMPLE: register attrs; ATT read.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();
    uint8_t v[] = {0x42};
    assert(sim_ble_attr_add(0x0010, 0x2A00, 0x01, (const uint8_t *)"X", 1) == 0);
    assert(sim_ble_attr_add(0x0012, 0x2A19, 0x01, v, 1) == 0);
    assert(sim_ble_attr_add(0x0014, 0x2A00, 0x00, v, 1) == 0); /* no read */
    uint8_t out[8]; size_t n = 0;
    assert(sim_ble_att_read(0x0012, out, sizeof out, &n) == 0);
    assert(n == 1 && out[0] == 0x42);
    assert(sim_ble_att_read(0x0014, out, sizeof out, &n) != 0);
    assert(sim_ble_attr_find(0x0010)->uuid16 == 0x2A00);
    puts("03-02 OK");
    return 0;
}
