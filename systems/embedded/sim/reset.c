#include "reset.h"

static uint32_t sticky;

void sim_rstc_reset(void) {
    sticky = SIM_RST_POR; /* power-on default after cold boot sketch */
}

void sim_rstc_or(uint32_t flags) {
    sticky |= (flags & SIM_RST_ALL);
}

uint32_t sim_rstc_get(void) {
    return sticky;
}

void sim_rstc_clear(uint32_t mask) {
    sticky &= ~(mask & SIM_RST_ALL);
}

const char *sim_rstc_decode_primary(uint32_t flags) {
    flags &= SIM_RST_ALL;
    if (flags & SIM_RST_POR) {
        return "POR";
    }
    if (flags & SIM_RST_BOR) {
        return "BOR";
    }
    if (flags & SIM_RST_PIN) {
        return "PIN";
    }
    if (flags & SIM_RST_WDT) {
        return "WDT";
    }
    if (flags & SIM_RST_SOFT) {
        return "SOFT";
    }
    if (flags & SIM_RST_LOW_POWER) {
        return "LOW_POWER";
    }
    return "NONE";
}
