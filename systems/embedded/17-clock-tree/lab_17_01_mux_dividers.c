/*
 * Lab 17-01 — Clock mux + dividers
 *
 * WHY: Wrong SYSCLK source or dividers break baud, timers, and USB simultaneously.
 *
 * WORKED EXAMPLE: HSI → HSE/PLL after ready; AHB/APB divide; assert Hz.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdint.h>
#include <stdio.h>
#include "sim/sim.h"

int main(void) {
    sim_reset_all();

    assert(sim_clock_src() == SIM_CLK_SRC_HSI);
    assert(sim_clock_sysclk_hz() == SIM_CLK_HSI_HZ);

    /* HSE/PLL rejected until crystal ready. */
    assert(sim_clock_select_src(SIM_CLK_SRC_HSE) == -1);
    assert(sim_clock_select_src(SIM_CLK_SRC_PLL) == -1);

    sim_clock_hse_ready(1);
    assert(sim_clock_select_src(SIM_CLK_SRC_HSE) == 0);
    assert(sim_clock_sysclk_hz() == SIM_CLK_HSE_HZ);

    assert(sim_clock_select_src(SIM_CLK_SRC_PLL) == 0);
    assert(sim_clock_sysclk_hz() == SIM_CLK_HSE_HZ * SIM_CLK_PLL_MULT);

    assert(sim_clock_set_dividers(2, 2) == 0);
    assert(sim_clock_sysclk_hz() == (SIM_CLK_HSE_HZ * SIM_CLK_PLL_MULT) / 2u);
    assert(sim_clock_apb_hz() == sim_clock_sysclk_hz() / 2u);

    assert(sim_clock_set_dividers(0, 1) == -1); /* reject zero divider */

    puts("17-01 OK");
    return 0;
}
