#ifndef MASTERCODER_SIM_RF_H
#define MASTERCODER_SIM_RF_H
#include <stddef.h>
#include <stdint.h>

#define SIM_RF_BINS 16

void sim_rf_reset(void);
void sim_rf_set_bin_power(int bin, int8_t dbm);
int8_t sim_rf_bin_power(int bin);
/* Free-space path loss sketch (dB): 20*log10(d_m) + 20*log10(f_mhz) - 27.55 */
int sim_rf_fspl_db(unsigned dist_m, unsigned freq_mhz);
unsigned sim_rf_duty_permille(unsigned on_us, unsigned period_us);
int sim_rf_collide(unsigned a_on, unsigned a_period, unsigned b_on, unsigned b_period, unsigned slots);

#endif
