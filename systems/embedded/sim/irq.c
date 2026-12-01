#include "irq.h"
#include <string.h>

static sim_isr_t handlers[SIM_IRQ_COUNT];
static uint32_t enabled;
static uint32_t pending;
static int crit_depth;
static int isr_depth;

void sim_irq_reset(void) {
    memset(handlers, 0, sizeof(handlers));
    enabled = 0;
    pending = 0;
    crit_depth = 0;
    isr_depth = 0;
}

void sim_irq_register(int irq, sim_isr_t handler) {
    if (irq >= 0 && irq < SIM_IRQ_COUNT) {
        handlers[irq] = handler;
    }
}

void sim_irq_enable(int irq) {
    if (irq >= 0 && irq < SIM_IRQ_COUNT) {
        enabled |= (1u << irq);
    }
}

void sim_irq_disable(int irq) {
    if (irq >= 0 && irq < SIM_IRQ_COUNT) {
        enabled &= ~(1u << irq);
    }
}

void sim_irq_pend(int irq) {
    if (irq >= 0 && irq < SIM_IRQ_COUNT) {
        pending |= (1u << irq);
    }
}

void sim_irq_dispatch(void) {
    if (crit_depth > 0) {
        return;
    }
    for (int i = 0; i < SIM_IRQ_COUNT; i++) {
        uint32_t bit = 1u << i;
        if ((pending & bit) && (enabled & bit) && handlers[i]) {
            pending &= ~bit;
            isr_depth++;
            handlers[i]();
            isr_depth--;
        }
    }
}

void sim_critical_enter(void) {
    crit_depth++;
}

void sim_critical_exit(void) {
    if (crit_depth > 0) {
        crit_depth--;
    }
}

int sim_in_critical(void) {
    return crit_depth > 0;
}

int sim_in_isr(void) {
    return isr_depth > 0;
}

uint32_t sim_irq_pending_mask(void) {
    return pending;
}
