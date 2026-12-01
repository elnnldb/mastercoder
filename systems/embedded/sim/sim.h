/*
 * Host-side simulated HAL for MasterCoder Embedded.
 * Labs compile and self-test on macOS/Linux — no MCU required.
 */
#ifndef MASTERCODER_SIM_H
#define MASTERCODER_SIM_H

#include "mmio.h"
#include "irq.h"
#include "uart.h"
#include "systick.h"
#include "bus.h"
#include "clock.h"
#include "rtc.h"
#include "reset.h"

/* Reset every simulated peripheral to a known power-on state. */
static inline void sim_reset_all(void) {
    sim_mmio_reset();
    sim_irq_reset();
    sim_uart_reset();
    sim_systick_reset();
    sim_bus_reset();
    sim_clock_reset();
    sim_rtc_reset();
    sim_rstc_reset();
}

#endif /* MASTERCODER_SIM_H */
