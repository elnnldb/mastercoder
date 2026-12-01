/*
 * Lab 05-02 — SIP Via header sketch
 *
 * WHY: Via records hop; branch param correlates transactions.
 *
 * WORKED EXAMPLE: extract branch=z9hG4bK776asdhds
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

static int extract_branch(const char *via, char *out, size_t outsz) {
    const char *p = strstr(via, "branch=");
    if (!p) return -1;
    p += 7;
    size_t i = 0;
    while (p[i] && p[i] != ';' && p[i] != '\r' && p[i] != ' ' && i + 1 < outsz) {
        out[i] = p[i];
        i++;
    }
    if (i == 0) return -1;
    out[i] = 0;
    return 0;
}

int main(void) {
    char branch[64];
    const char *via =
        "Via: SIP/2.0/UDP pc33.atlanta.com;branch=z9hG4bK776asdhds;rport\r\n";
    assert(extract_branch(via, branch, sizeof branch) == 0);
    assert(strcmp(branch, "z9hG4bK776asdhds") == 0);
    assert(extract_branch("Via: SIP/2.0/UDP x\r\n", branch, sizeof branch) < 0);
    puts("05-02 OK");
    return 0;
}
