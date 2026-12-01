/*
 * Lab 11-02 — Parse nm-like lines: "T _foo" / "U _bar" / "D _baz"
 */
#include <assert.h>
#include <stdio.h>
#include <string.h>

typedef enum { NM_TEXT, NM_DATA, NM_UNDEF, NM_OTHER } nm_kind_t;

nm_kind_t nm_kind(char type_char) {
    switch (type_char) {
    case 'T': case 't': return NM_TEXT;
    case 'D': case 'd': case 'S': case 's': return NM_DATA;
    case 'U': return NM_UNDEF;
    default: return NM_OTHER;
    }
}

int parse_nm_line(const char *line, char *type_out, char *name_out, size_t nlen) {
    if (!line || !type_out || !name_out || nlen == 0) return -1;
    /* formats: "T _sym" or "0000000000000000 T _sym" */
    const char *p = line;
    while (*p == ' ') p++;
    if (!*p) return -1;
    /* short form: single type char, space, then name */
    if (p[1] == ' ' || p[1] == '\t') {
        *type_out = p[0];
        p += 2;
        while (*p == ' ' || *p == '\t') p++;
        if (!*p) return -1;
        snprintf(name_out, nlen, "%s", p);
        return 0;
    }
    /* long form: hex address, space, type, space, name */
    while (*p && *p != ' ' && *p != '\t') p++;
    while (*p == ' ' || *p == '\t') p++;
    if (!*p) return -1;
    *type_out = *p++;
    while (*p == ' ' || *p == '\t') p++;
    if (!*p) return -1;
    snprintf(name_out, nlen, "%s", p);
    return 0;
}

int main(void) {
    char t, name[64];
    assert(parse_nm_line("T _asm_public_add", &t, name, sizeof name) == 0);
    assert(t == 'T' && strcmp(name, "_asm_public_add") == 0);
    assert(nm_kind(t) == NM_TEXT);
    assert(parse_nm_line("0000000000000000 U _printf", &t, name, sizeof name) == 0);
    assert(t == 'U' && nm_kind(t) == NM_UNDEF);
    assert(parse_nm_line("D _g_counter", &t, name, sizeof name) == 0);
    assert(nm_kind(t) == NM_DATA);
    puts("11-02 OK");
    return 0;
}
