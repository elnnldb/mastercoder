#ifndef MASTERCODER_SIM_IRQ_H
#define MASTERCODER_SIM_IRQ_H

#include <stdint.h>

#define SIM_IRQ_COUNT 16

typedef void (*sim_isr_t)(void);

void sim_irq_reset(void);
void sim_irq_register(int irq, sim_isr_t handler);
void sim_irq_enable(int irq);
void sim_irq_disable(int irq);
void sim_irq_pend(int irq);

/* Run pending enabled ISRs (host substitute for NVIC). */
void sim_irq_dispatch(void);

/* Nested critical section: mask dispatch while held. */
void sim_critical_enter(void);
void sim_critical_exit(void);
int sim_in_critical(void);
int sim_in_isr(void);

uint32_t sim_irq_pending_mask(void);

#endif /* MASTERCODER_SIM_IRQ_H */
