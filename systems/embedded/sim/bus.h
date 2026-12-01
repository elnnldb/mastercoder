#ifndef MASTERCODER_SIM_BUS_H
#define MASTERCODER_SIM_BUS_H

#include <stddef.h>
#include <stdint.h>

/* Tiny SPI/I2C transaction sketch for host labs. */

typedef enum {
    SIM_BUS_IDLE = 0,
    SIM_BUS_START,
    SIM_BUS_ADDR,
    SIM_BUS_DATA,
    SIM_BUS_STOP,
    SIM_BUS_ERROR
} sim_bus_state_t;

typedef struct {
    sim_bus_state_t state;
    uint8_t addr;
    uint8_t tx[32];
    uint8_t rx[32];
    size_t tx_len;
    size_t rx_len;
    size_t idx;
    unsigned nacks;
    unsigned partial_writes;
    int fail_next; /* test hook: force next byte fail */
} sim_bus_t;

extern sim_bus_t sim_spi0;
extern sim_bus_t sim_i2c0;

void sim_bus_reset(void);

/* SPI: full-duplex byte stream under CS. */
int sim_spi_begin(uint8_t cs_id);
int sim_spi_xfer(const uint8_t *tx, uint8_t *rx, size_t n);
void sim_spi_end(void);

/* I2C: start/addr/data/stop state machine. */
int sim_i2c_start(uint8_t addr7, int read);
int sim_i2c_write(const uint8_t *data, size_t n);
int sim_i2c_read(uint8_t *data, size_t n);
int sim_i2c_stop(void);

void sim_bus_fail_next(sim_bus_t *b);

#endif /* MASTERCODER_SIM_BUS_H */
