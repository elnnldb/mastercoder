"""Lab 04-01 — Secret redaction

**WHY:** Secrets in logs are incidents. Redact before emit.
**WORKED EXAMPLE:** Authorization: Bearer ***REDACTED***
**HARD MODE:** Rebuild patterns; never log raw tokens.
"""
from __future__ import annotations
import re

PATTERNS = [
    (re.compile(r"(?i)(authorization:\s*bearer\s+)(\S+)"), r"\1***REDACTED***"),
    (re.compile(r"(?i)(api[_-]?key\s*[=:]\s*)(\S+)"), r"\1***REDACTED***"),
    (re.compile(r"(?i)(password\s*[=:]\s*)(\S+)"), r"\1***REDACTED***"),
]

def redact(text: str) -> str:
    out = text
    for pat, repl in PATTERNS:
        out = pat.sub(repl, out)
    return out
