/*
 * Lab 07-02 — TLS content type classify
 *
 * WHY: Map record type bytes to names for logging / policy.
 *
 * WORKED EXAMPLE: 20=CCS, 21=Alert, 22=Handshake, 23=AppData.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

static const char *tls_type_name(unsigned t) {
    switch (t) {
    case 20: return "ChangeCipherSpec";
    case 21: return "Alert";
    case 22: return "Handshake";
    case 23: return "ApplicationData";
    default: return "Unknown";
    }
}

int main(void) {
    assert(strcmp(tls_type_name(22), "Handshake") == 0);
    assert(strcmp(tls_type_name(23), "ApplicationData") == 0);
    assert(strcmp(tls_type_name(99), "Unknown") == 0);
    puts("07-02 OK");
    return 0;
}
