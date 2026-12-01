#ifndef MASTERCODER_SIM_RESET_H
#define MASTERCODER_SIM_RESET_H

#include <stdint.h>

/*
 * Sticky reset-cause register sketch (RCC / RCM style).
 * Bits OR together; software clears after reading.
 */

#define SIM_RST_POR       (1u << 0)
#define SIM_RST_BOR       (1u << 1)
#define SIM_RST_PIN       (1u << 2)
#define SIM_RST_WDT       (1u << 3)
#define SIM_RST_SOFT      (1u << 4)
#define SIM_RST_LOW_POWER (1u << 5)

#define SIM_RST_ALL \
    (SIM_RST_POR | SIM_RST_BOR | SIM_RST_PIN | SIM_RST_WDT | SIM_RST_SOFT | SIM_RST_LOW_POWER)

void sim_rstc_reset(void);

/* OR flags into the sticky register (hardware sets; tests inject). */
void sim_rstc_or(uint32_t flags);

uint32_t sim_rstc_get(void);

/* Clear selected sticky bits (W1C-style software clear). */
void sim_rstc_clear(uint32_t mask);

/*
 * Decode primary cause for logging: priority POR > BOR > PIN > WDT > SOFT > LOW_POWER.
 * Returns a stable string literal; "NONE" if no bits set.
 */
const char *sim_rstc_decode_primary(uint32_t flags);

#endif /* MASTERCODER_SIM_RESET_H */
