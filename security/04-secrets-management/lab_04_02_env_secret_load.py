"""Lab 04-02 — Env secret load (no leak)

**WHY:** Load secrets from env; never echo them in errors.
**WORKED EXAMPLE:** missing KEY → error without value dump.
**HARD MODE:** Rebuild loader with safe error messages.
"""
from __future__ import annotations
import os
from dataclasses import dataclass

@dataclass(frozen=True)
class Secret:
    name: str
    value: str

    def __repr__(self) -> str:
        return f"Secret(name={self.name!r}, value=***)"

    def __str__(self) -> str:
        return "***"

class SecretLoadError(RuntimeError):
    pass

def load_secret(name: str, env: dict[str, str] | None = None) -> Secret:
    env = os.environ if env is None else env
    if name not in env or not env[name]:
        raise SecretLoadError(f"missing required secret: {name}")
    return Secret(name, env[name])
