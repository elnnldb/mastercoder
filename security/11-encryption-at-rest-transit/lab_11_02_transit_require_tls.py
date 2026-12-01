"""Lab 11-02 — Transit TLS required gate

**WHY:** Sensitive data in transit must use TLS (or equivalent).
**WORKED EXAMPLE:** http:// denied for confidential; https:// ok.
**HARD MODE:** Rebuild URL policy gate.
"""
from __future__ import annotations
from urllib.parse import urlparse
from lab_10_01_classify_label import Classification

def transit_allowed(url: str, classification: Classification) -> bool:
    p = urlparse(url)
    if classification in {Classification.CONFIDENTIAL, Classification.RESTRICTED}:
        return p.scheme == "https"
    return p.scheme in {"http", "https"}
