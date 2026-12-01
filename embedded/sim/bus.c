#include "bus.h"
#include <string.h>

sim_bus_t sim_spi0;
sim_bus_t sim_i2c0;

static void bus_clear(sim_bus_t *b) {
    memset(b, 0, sizeof(*b));
    b->state = SIM_BUS_IDLE;
}

void sim_bus_reset(void) {
    bus_clear(&sim_spi0);
    bus_clear(&sim_i2c0);
}

void sim_bus_fail_next(sim_bus_t *b) {
    b->fail_next = 1;
}

int sim_spi_begin(uint8_t cs_id) {
    (void)cs_id;
    if (sim_spi0.state != SIM_BUS_IDLE) {
        sim_spi0.state = SIM_BUS_ERROR;
        return -1;
    }
    sim_spi0.state = SIM_BUS_START;
    sim_spi0.idx = 0;
    sim_spi0.tx_len = 0;
    sim_spi0.rx_len = 0;
    return 0;
}

int sim_spi_xfer(const uint8_t *tx, uint8_t *rx, size_t n) {
    if (sim_spi0.state != SIM_BUS_START && sim_spi0.state != SIM_BUS_DATA) {
        return -1;
    }
    sim_spi0.state = SIM_BUS_DATA;
    for (size_t i = 0; i < n; i++) {
        if (sim_spi0.fail_next) {
            sim_spi0.fail_next = 0;
            sim_spi0.partial_writes++;
            sim_spi0.state = SIM_BUS_ERROR;
            return (int)i;
        }
        uint8_t out = tx ? tx[i] : 0xFF;
        /* Loopback + invert: deterministic "device" response for labs. */
        uint8_t in = (uint8_t)(~out);
        if (sim_spi0.tx_len < sizeof(sim_spi0.tx)) {
            sim_spi0.tx[sim_spi0.tx_len++] = out;
        }
        if (sim_spi0.rx_len < sizeof(sim_spi0.rx)) {
            sim_spi0.rx[sim_spi0.rx_len++] = in;
        }
        if (rx) {
            rx[i] = in;
        }
    }
    return (int)n;
}

void sim_spi_end(void) {
    sim_spi0.state = SIM_BUS_IDLE;
}

int sim_i2c_start(uint8_t addr7, int read) {
    if (sim_i2c0.state != SIM_BUS_IDLE && sim_i2c0.state != SIM_BUS_STOP) {
        sim_i2c0.nacks++;
        sim_i2c0.state = SIM_BUS_ERROR;
        return -1;
    }
    sim_i2c0.state = SIM_BUS_ADDR;
    sim_i2c0.addr = (uint8_t)((addr7 << 1) | (read ? 1 : 0));
    sim_i2c0.idx = 0;
    sim_i2c0.tx_len = 0;
    sim_i2c0.rx_len = 0;
    sim_i2c0.state = SIM_BUS_DATA;
    return 0;
}

int sim_i2c_write(const uint8_t *data, size_t n) {
    if (sim_i2c0.state != SIM_BUS_DATA) {
        return -1;
    }
    for (size_t i = 0; i < n; i++) {
        if (sim_i2c0.fail_next) {
            sim_i2c0.fail_next = 0;
            sim_i2c0.nacks++;
            sim_i2c0.partial_writes++;
            sim_i2c0.state = SIM_BUS_ERROR;
            return (int)i;
        }
        if (sim_i2c0.tx_len < sizeof(sim_i2c0.tx)) {
            sim_i2c0.tx[sim_i2c0.tx_len++] = data[i];
        }
    }
    return (int)n;
}

int sim_i2c_read(uint8_t *data, size_t n) {
    if (sim_i2c0.state != SIM_BUS_DATA) {
        return -1;
    }
    for (size_t i = 0; i < n; i++) {
        /* Echo back prior TX pattern or addr-derived bytes. */
        uint8_t v = (i < sim_i2c0.tx_len) ? sim_i2c0.tx[i] : (uint8_t)(sim_i2c0.addr + i);
        data[i] = v;
        if (sim_i2c0.rx_len < sizeof(sim_i2c0.rx)) {
            sim_i2c0.rx[sim_i2c0.rx_len++] = v;
        }
    }
    return (int)n;
}

int sim_i2c_stop(void) {
    if (sim_i2c0.state == SIM_BUS_ERROR) {
        sim_i2c0.state = SIM_BUS_IDLE;
        return -1;
    }
    sim_i2c0.state = SIM_BUS_IDLE;
    return 0;
}
