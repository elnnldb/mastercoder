#include "clock.h"

static sim_clk_src_t src;
static int hse_ready;
static uint32_t ahb_div;
static uint32_t apb_div;
static uint8_t gate_on[SIM_CLK_PERIPH_COUNT];
static uint8_t periph_on[SIM_CLK_PERIPH_COUNT];

static uint32_t source_hz(void) {
    switch (src) {
    case SIM_CLK_SRC_HSE:
        return SIM_CLK_HSE_HZ;
    case SIM_CLK_SRC_PLL:
        return SIM_CLK_HSE_HZ * SIM_CLK_PLL_MULT;
    case SIM_CLK_SRC_HSI:
    default:
        return SIM_CLK_HSI_HZ;
    }
}

void sim_clock_reset(void) {
    src = SIM_CLK_SRC_HSI;
    hse_ready = 0;
    ahb_div = 1;
    apb_div = 1;
    for (int i = 0; i < SIM_CLK_PERIPH_COUNT; i++) {
        gate_on[i] = 0;
        periph_on[i] = 0;
    }
}

void sim_clock_hse_ready(int ready) {
    hse_ready = ready ? 1 : 0;
}

int sim_clock_select_src(sim_clk_src_t s) {
    if (s == SIM_CLK_SRC_HSE || s == SIM_CLK_SRC_PLL) {
        if (!hse_ready) {
            return -1;
        }
    }
    if (s != SIM_CLK_SRC_HSI && s != SIM_CLK_SRC_HSE && s != SIM_CLK_SRC_PLL) {
        return -1;
    }
    src = s;
    return 0;
}

sim_clk_src_t sim_clock_src(void) {
    return src;
}

int sim_clock_set_dividers(uint32_t ahb, uint32_t apb) {
    if (ahb == 0 || apb == 0) {
        return -1;
    }
    ahb_div = ahb;
    apb_div = apb;
    return 0;
}

uint32_t sim_clock_sysclk_hz(void) {
    return source_hz() / ahb_div;
}

uint32_t sim_clock_apb_hz(void) {
    return sim_clock_sysclk_hz() / apb_div;
}

int sim_clock_gate_enable(sim_clk_periph_t p) {
    if (p < 0 || p >= SIM_CLK_PERIPH_COUNT) {
        return -1;
    }
    gate_on[p] = 1;
    return 0;
}

int sim_clock_gate_disable(sim_clk_periph_t p) {
    if (p < 0 || p >= SIM_CLK_PERIPH_COUNT) {
        return -1;
    }
    gate_on[p] = 0;
    periph_on[p] = 0; /* ungating forces peripheral off */
    return 0;
}

int sim_clock_gate_is_on(sim_clk_periph_t p) {
    if (p < 0 || p >= SIM_CLK_PERIPH_COUNT) {
        return 0;
    }
    return gate_on[p];
}

int sim_clock_periph_enable(sim_clk_periph_t p) {
    if (p < 0 || p >= SIM_CLK_PERIPH_COUNT) {
        return -1;
    }
    if (!gate_on[p]) {
        periph_on[p] = 0;
        return -1; /* fail-closed */
    }
    periph_on[p] = 1;
    return 0;
}

int sim_clock_periph_disable(sim_clk_periph_t p) {
    if (p < 0 || p >= SIM_CLK_PERIPH_COUNT) {
        return -1;
    }
    periph_on[p] = 0;
    return 0;
}

int sim_clock_periph_is_enabled(sim_clk_periph_t p) {
    if (p < 0 || p >= SIM_CLK_PERIPH_COUNT) {
        return 0;
    }
    return periph_on[p];
}
