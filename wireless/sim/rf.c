#include "rf.h"
#include <math.h>

static int8_t bins[SIM_RF_BINS];

void sim_rf_reset(void) {
    for (int i = 0; i < SIM_RF_BINS; i++) bins[i] = -100;
}

void sim_rf_set_bin_power(int bin, int8_t dbm) {
    if (bin >= 0 && bin < SIM_RF_BINS) bins[bin] = dbm;
}

int8_t sim_rf_bin_power(int bin) {
    if (bin < 0 || bin >= SIM_RF_BINS) return -127;
    return bins[bin];
}

int sim_rf_fspl_db(unsigned dist_m, unsigned freq_mhz) {
    if (dist_m == 0) dist_m = 1;
    if (freq_mhz == 0) freq_mhz = 1;
    double db = 20.0 * log10((double)dist_m) + 20.0 * log10((double)freq_mhz) - 27.55;
    return (int)(db + 0.5);
}

unsigned sim_rf_duty_permille(unsigned on_us, unsigned period_us) {
    if (period_us == 0) return 0;
    return (unsigned)((on_us * 1000ull) / period_us);
}

int sim_rf_collide(unsigned a_on, unsigned a_period, unsigned b_on, unsigned b_period, unsigned slots) {
    unsigned collisions = 0;
    for (unsigned t = 0; t < slots; t++) {
        int a = (a_period && (t % a_period) < a_on);
        int b = (b_period && (t % b_period) < b_on);
        if (a && b) collisions++;
    }
    return (int)collisions;
}
