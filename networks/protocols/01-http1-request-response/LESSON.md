# 01 — HTTP/1.1 request/response

Proxies and origin servers die on request-line smuggling and missing CRLF: the first line gates method/path/version, and `Content-Length` drives how many body bytes you still owe. Mis-parse either and you desync keep-alive or accept a request-smuggle.

## Mental model

Request line → headers → optional body sized by length (or chunked, later). Response status + headers mirror the same CRLF discipline.

## Diagram

```text
  Client                              Origin / Proxy
    │                                       │
    │  GET /x HTTP/1.1\r\n                  │
    │  Host: example\r\n                    │
    │  Content-Length: 5\r\n                │
    │  \r\n                                 │
    │  hello                                │
    │──────────────────────────────────────►│
    │                                       │
    │  HTTP/1.1 200 OK\r\n                  │
    │  Content-Length: 5\r\n                │
    │  \r\nhello                            │
    │◄──────────────────────────────────────│

  Request-line: METHOD SP request-target SP HTTP-version CRLF
  Status-line:  HTTP-version SP code SP reason CRLF
```

## Labs

- `01-01` — Request line parse (`lab_01_01_request_line_parse.c`)
- `01-02` — Response status + headers (`lab_01_02_response_status_headers.c`)

```bash
make lab ID=01-01
```

## Common Mistakes

Accepting LF-only line endings; reading body before validating `Content-Length`; treating truncated first line as a complete request.

## Checkpoint

1. Where does the request line end, and why must that delimiter be exact?
2. Why reject a missing CRLF instead of inventing one?
3. How does `Content-Length` decide when the message is complete?
4. What breaks on keep-alive if you under-read or over-read the body?

## Standards

- **PRIMARY:** RFC 9110 (HTTP Semantics); RFC 9112 (HTTP/1.1)
- See also track [REFERENCES.md](../REFERENCES.md)
