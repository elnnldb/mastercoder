#include "uart.h"
#include <string.h>

sim_uart_t sim_uart0;

static void ring_reset(sim_uart_ring_t *r) {
    memset(r, 0, sizeof(*r));
}

static int ring_push(sim_uart_ring_t *r, uint8_t c) {
    if (r->count >= SIM_UART_RING) {
        r->overrun++;
        return -1;
    }
    r->buf[r->head] = c;
    r->head = (r->head + 1) % SIM_UART_RING;
    r->count++;
    return 0;
}

static int ring_pop(sim_uart_ring_t *r, uint8_t *c) {
    if (r->count == 0) {
        return -1;
    }
    *c = r->buf[r->tail];
    r->tail = (r->tail + 1) % SIM_UART_RING;
    r->count--;
    return 0;
}

void sim_uart_reset(void) {
    ring_reset(&sim_uart0.rx);
    ring_reset(&sim_uart0.tx);
}

int sim_uart_inject_rx(const uint8_t *data, size_t n) {
    for (size_t i = 0; i < n; i++) {
        if (ring_push(&sim_uart0.rx, data[i]) != 0) {
            return -1;
        }
    }
    return 0;
}

size_t sim_uart_capture_tx(uint8_t *out, size_t max) {
    size_t n = 0;
    uint8_t c;
    while (n < max && ring_pop(&sim_uart0.tx, &c) == 0) {
        out[n++] = c;
    }
    return n;
}

int sim_uart_putc(uint8_t c) {
    return ring_push(&sim_uart0.tx, c);
}

int sim_uart_getc(uint8_t *c) {
    return ring_pop(&sim_uart0.rx, c);
}

size_t sim_uart_write(const uint8_t *data, size_t n) {
    size_t w = 0;
    for (; w < n; w++) {
        if (sim_uart_putc(data[w]) != 0) {
            break;
        }
    }
    return w;
}

size_t sim_uart_read(uint8_t *out, size_t max) {
    size_t r = 0;
    for (; r < max; r++) {
        if (sim_uart_getc(&out[r]) != 0) {
            break;
        }
    }
    return r;
}

unsigned sim_uart_rx_overruns(void) {
    return sim_uart0.rx.overrun;
}

void sim_uart_set_framing_error(void) {
    sim_uart0.rx.framing_err++;
}

unsigned sim_uart_framing_errors(void) {
    return sim_uart0.rx.framing_err;
}

void sim_uart_clear_errors(void) {
    sim_uart0.rx.overrun = 0;
    sim_uart0.rx.framing_err = 0;
}
