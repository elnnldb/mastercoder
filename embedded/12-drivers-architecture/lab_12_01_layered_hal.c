/*
 * Lab 12-01 — Layered HAL
 *
 * WHY: Apps that poke registers directly cannot be ported or tested.
 *
 * WORKED EXAMPLE: app → led_driver → hal_gpio → sim MMIO.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define REG_ODR 11

/* HAL */
void hal_gpio_write(unsigned pin, int level) {
    if (level) {
        sim_bit_set(&sim_mmio[REG_ODR], 1u << pin);
    } else {
        sim_bit_clear(&sim_mmio[REG_ODR], 1u << pin);
    }
}

int hal_gpio_read_out(unsigned pin) {
    return sim_bit_test(&sim_mmio[REG_ODR], 1u << pin);
}

/* Driver */
void led_on(unsigned pin) { hal_gpio_write(pin, 1); }
void led_off(unsigned pin) { hal_gpio_write(pin, 0); }

/* App */
void app_blink_once(unsigned pin) {
    led_on(pin);
    led_off(pin);
}

int main(void) {
    sim_reset_all();
    led_on(2);
    assert(hal_gpio_read_out(2) == 1);
    app_blink_once(2);
    assert(hal_gpio_read_out(2) == 0);
    puts("12-01 OK");
    return 0;
}
