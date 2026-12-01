"""Lab 07-02 — Hostname verify sketch

**WHY:** TLS without hostname checks enables MITM.
**WORKED EXAMPLE:** api.example.com matches *.example.com.
**HARD MODE:** Rebuild matcher; no partial suffix tricks.
"""
from __future__ import annotations

def hostname_matches(cert_name: str, host: str) -> bool:
    cert_name = cert_name.lower().rstrip(".")
    host = host.lower().rstrip(".")
    if cert_name.startswith("*."):
        suffix = cert_name[1:]  # .example.com
        if not host.endswith(suffix):
            return False
        left = host[: -len(suffix)]
        return left != "" and "." not in left
    return cert_name == host
