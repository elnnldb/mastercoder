#ifndef MASTERCODER_SIM_CLOCK_H
#define MASTERCODER_SIM_CLOCK_H

#include <stdint.h>

/* Host sketch of a simple clock tree: mux + dividers + peripheral gates. */

#define SIM_CLK_HSI_HZ 16000000u
#define SIM_CLK_HSE_HZ 8000000u
#define SIM_CLK_PLL_MULT 9u /* HSE * 9 → 72 MHz sketch */

typedef enum {
    SIM_CLK_SRC_HSI = 0,
    SIM_CLK_SRC_HSE,
    SIM_CLK_SRC_PLL
} sim_clk_src_t;

typedef enum {
    SIM_CLK_PERIPH_UART0 = 0,
    SIM_CLK_PERIPH_SPI0,
    SIM_CLK_PERIPH_I2C0,
    SIM_CLK_PERIPH_COUNT
} sim_clk_periph_t;

void sim_clock_reset(void);

/* HSE must be "ready" before selecting HSE or PLL. */
void sim_clock_hse_ready(int ready);

int sim_clock_select_src(sim_clk_src_t src); /* 0 ok, -1 invalid mux */
sim_clk_src_t sim_clock_src(void);

/* Dividers must be >= 1. sysclk = source_hz / ahb_div; apb = sysclk / apb_div. */
int sim_clock_set_dividers(uint32_t ahb_div, uint32_t apb_div);
uint32_t sim_clock_sysclk_hz(void);
uint32_t sim_clock_apb_hz(void);

int sim_clock_gate_enable(sim_clk_periph_t p);
int sim_clock_gate_disable(sim_clk_periph_t p);
int sim_clock_gate_is_on(sim_clk_periph_t p);

/*
 * Fail-closed: enabling a peripheral without its clock gate returns -1
 * and leaves the peripheral disabled.
 */
int sim_clock_periph_enable(sim_clk_periph_t p);
int sim_clock_periph_disable(sim_clk_periph_t p);
int sim_clock_periph_is_enabled(sim_clk_periph_t p);

#endif /* MASTERCODER_SIM_CLOCK_H */
