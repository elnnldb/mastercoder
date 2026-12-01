#ifndef MASTERCODER_SIM_UART_H
#define MASTERCODER_SIM_UART_H

#include <stddef.h>
#include <stdint.h>

#define SIM_UART_RING 64

typedef struct {
    uint8_t buf[SIM_UART_RING];
    size_t head; /* next write */
    size_t tail; /* next read */
    size_t count;
    unsigned overrun;
    unsigned framing_err;
} sim_uart_ring_t;

typedef struct {
    sim_uart_ring_t rx;
    sim_uart_ring_t tx;
} sim_uart_t;

extern sim_uart_t sim_uart0;

void sim_uart_reset(void);

/* Soft inject (test harness → RX) / soft capture (TX → harness). */
int sim_uart_inject_rx(const uint8_t *data, size_t n);
size_t sim_uart_capture_tx(uint8_t *out, size_t max);

/* Driver-facing API. */
int sim_uart_putc(uint8_t c);
int sim_uart_getc(uint8_t *c);
size_t sim_uart_write(const uint8_t *data, size_t n);
size_t sim_uart_read(uint8_t *out, size_t max);
unsigned sim_uart_rx_overruns(void);
void sim_uart_set_framing_error(void);
unsigned sim_uart_framing_errors(void);
void sim_uart_clear_errors(void);

#endif /* MASTERCODER_SIM_UART_H */
