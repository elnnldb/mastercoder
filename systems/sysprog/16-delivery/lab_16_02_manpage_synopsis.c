/*
 * Lab 16-02 — manpage SYNOPSIS parse sketch
 *
 * WHY: The SYNOPSIS line is part of the public contract. Tooling can extract
 * function names from a simplified manpage fragment for docs checks.
 *
 * WORKED EXAMPLE: extract "reactor_wait" from a SYNOPSIS block line.
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <ctype.h>
#include <stdio.h>
#include <string.h>

/* From a C declaration line like "int reactor_wait(reactor_t *r, int ms);",
 * copy the function name into out. Returns 0 on success. */
int synopsis_func_name(const char *decl, char *out, size_t outlen) {
    if (!decl || !out || outlen == 0) return -1;
    const char *paren = strchr(decl, '(');
    if (!paren) return -1;
    const char *end = paren;
    while (end > decl && (isalnum((unsigned char)end[-1]) || end[-1] == '_')) end--;
    /* end now at start of identifier */
    size_t len = (size_t)(paren - end);
    if (len == 0 || len >= outlen) return -1;
    memcpy(out, end, len);
    out[len] = '\0';
    return 0;
}

int main(void) {
    char name[64];
    assert(synopsis_func_name("int reactor_wait(reactor_t *r, int ms);", name, sizeof name) == 0);
    assert(strcmp(name, "reactor_wait") == 0);
    assert(synopsis_func_name("void secure_wipe(void *p, size_t n);", name, sizeof name) == 0);
    assert(strcmp(name, "secure_wipe") == 0);
    assert(synopsis_func_name("no paren", name, sizeof name) != 0);
    puts("16-02 OK");
    return 0;
}
