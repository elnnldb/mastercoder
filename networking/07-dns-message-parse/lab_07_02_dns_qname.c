/*
 * Lab 07-02 — DNS QNAME parse
 *
 * WHY: QNAME is length-prefixed labels — parse a self-made name.
 *
 * WORKED EXAMPLE: Decode www.example.com labels.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

int parse_qname(const unsigned char *p, size_t n, char *out, size_t outn, size_t *consumed) {
    size_t i = 0, o = 0;
    int labels = 0;
    while (i < n) {
        unsigned char len = p[i++];
        if (len == 0) {
            if (o == 0) { if (outn) out[0] = '\0'; }
            else if (o < outn) out[o] = '\0';
            else return -1;
            *consumed = i;
            return labels;
        }
        if (len > 63 || i + len > n) return -1;
        if (labels && o + 1 < outn) out[o++] = '.';
        if (o + len >= outn) return -1;
        memcpy(out + o, p + i, len);
        o += len;
        i += len;
        labels++;
    }
    return -1;
}

int main(void) {
    unsigned char q[] = {
        3,'w','w','w', 7,'e','x','a','m','p','l','e', 3,'c','o','m', 0
    };
    char name[64];
    size_t used = 0;
    assert(parse_qname(q, sizeof q, name, sizeof name, &used) == 3);
    assert(strcmp(name, "www.example.com") == 0);
    assert(used == sizeof q);
    puts("07-02 OK");
    return 0;
}
