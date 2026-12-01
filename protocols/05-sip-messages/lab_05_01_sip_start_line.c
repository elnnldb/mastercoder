/*
 * Lab 05-01 — SIP start line
 *
 * WHY: Request: METHOD Request-URI SIP/2.0; Response: SIP/2.0 code reason.
 *
 * WORKED EXAMPLE: INVITE sip:a@b SIP/2.0  and  SIP/2.0 200 OK
 *
 * HARD MODE: After green, delete bodies, re-implement blind in 48h.
 */

#include <assert.h>
#include <stdlib.h>
#include <stdio.h>
#include <string.h>

static int is_response(const char *line) {
    return strncmp(line, "SIP/2.0 ", 8) == 0;
}

static int parse_invite_method(const char *line, char *method, size_t msz) {
    const char *sp = strchr(line, ' ');
    if (!sp || !msz) return -1;
    size_t n = (size_t)(sp - line);
    if (n >= msz) return -1;
    memcpy(method, line, n);
    method[n] = 0;
    return 0;
}

static int response_code(const char *line) {
    if (!is_response(line)) return -1;
    return atoi(line + 8);
}

int main(void) {
    char method[16];
    assert(parse_invite_method("INVITE sip:a@b SIP/2.0\r\n", method, sizeof method) == 0);
    assert(strcmp(method, "INVITE") == 0);
    assert(is_response("SIP/2.0 200 OK\r\n"));
    assert(response_code("SIP/2.0 200 OK\r\n") == 200);
    assert(!is_response("INVITE sip:a@b SIP/2.0\r\n"));
    puts("05-01 OK");
    return 0;
}
