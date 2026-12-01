/*
 * Lab 02-01 — GPIO pin modes (HAL portability)
 *
 * WHY: Application code must not sprinkle raw register addresses.
 *
 * WORKED EXAMPLE: INPUT/OUTPUT/AF modes encoded in a small HAL over sim MMIO.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

#define REG_MODER 10
#define REG_ODR   11
#define REG_IDR   12

typedef enum { GPIO_IN = 0, GPIO_OUT = 1, GPIO_AF = 2 } gpio_mode_t;

void gpio_set_mode(unsigned pin, gpio_mode_t mode) {
    /* 2 bits per pin in MODER-style register. */
    uint32_t shift = pin * 2u;
    uint32_t v = sim_mmio_read(REG_MODER);
    v &= ~(3u << shift);
    v |= ((uint32_t)mode & 3u) << shift;
    sim_mmio_write(REG_MODER, v);
}

gpio_mode_t gpio_get_mode(unsigned pin) {
    uint32_t v = sim_mmio_read(REG_MODER);
    return (gpio_mode_t)((v >> (pin * 2u)) & 3u);
}

void gpio_write(unsigned pin, int level) {
    if (level) {
        sim_bit_set(&sim_mmio[REG_ODR], 1u << pin);
    } else {
        sim_bit_clear(&sim_mmio[REG_ODR], 1u << pin);
    }
}

int gpio_read(unsigned pin) {
    /* Inputs come from IDR (hardware); outputs may loop ODR in this sim. */
    uint32_t idr = sim_mmio_read(REG_IDR);
    return (idr >> pin) & 1u;
}

int main(void) {
    sim_reset_all();
    gpio_set_mode(3, GPIO_OUT);
    gpio_set_mode(4, GPIO_IN);
    gpio_set_mode(5, GPIO_AF);
    assert(gpio_get_mode(3) == GPIO_OUT);
    assert(gpio_get_mode(4) == GPIO_IN);
    assert(gpio_get_mode(5) == GPIO_AF);
    gpio_write(3, 1);
    assert(sim_bit_test(&sim_mmio[REG_ODR], 1u << 3));
    sim_mmio_poke(REG_IDR, 1u << 4);
    assert(gpio_read(4) == 1);
    puts("02-01 OK");
    return 0;
}
