/*
 * Lab 14-02 — Redact secrets in dumps
 *
 * WHY: When sharing crash dumps, redact tokens/keys.
 *
 * WORKED EXAMPLE: Mask substrings matching a pattern prefix.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdio.h>
#include <string.h>

void redact_prefix(char *s, const char *prefix) {
    size_t n = strlen(prefix);
    for (char *p = s; (p = strstr(p, prefix)) != NULL; ) {
        p += n;
        while (*p && *p != ' ' && *p != '\n') { *p = '*'; p++; }
    }
}

int main(void) {
    char buf[] = "token=abc123 end";
    redact_prefix(buf, "token=");
    assert(strcmp(buf, "token=****** end") == 0);
    puts("14-02 OK");
    return 0;
}
