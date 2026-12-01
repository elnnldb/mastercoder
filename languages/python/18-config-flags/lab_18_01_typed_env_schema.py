"""Lab 18-01 — typed env schema (fail-fast)

**WHY:** Missing/invalid env in production should crash at boot, not
corrupt a request hours later. A typed schema validates once.

**WORKED EXAMPLE:** load_config from mapping; int/bool/str/enum coerce;
ConfigError lists all problems.

**HARD MODE:** Add nested prefixes (APP_DB_HOST) and secret redaction in repr.
"""
from __future__ import annotations
from dataclasses import dataclass
from typing import Any, Mapping


class ConfigError(ValueError):
    def __init__(self, errors: list[str]):
        self.errors = errors
        super().__init__("; ".join(errors))


@dataclass(frozen=True)
class AppConfig:
    host: str
    port: int
    debug: bool
    log_level: str


_TRUE = {"1", "true", "yes", "on"}
_FALSE = {"0", "false", "no", "off"}
_LOG_LEVELS = {"DEBUG", "INFO", "WARNING", "ERROR"}


def _req(env: Mapping[str, str], key: str) -> str | None:
    val = env.get(key)
    if val is None or val == "":
        return None
    return val


def _parse_bool(raw: str, key: str) -> bool | str:
    low = raw.strip().lower()
    if low in _TRUE:
        return True
    if low in _FALSE:
        return False
    return f"{key}: expected bool, got {raw!r}"


def _parse_int(raw: str, key: str) -> int | str:
    try:
        return int(raw.strip())
    except ValueError:
        return f"{key}: expected int, got {raw!r}"


def load_config(env: Mapping[str, str]) -> AppConfig:
    """Parse APP_* keys; raise ConfigError with all failures (fail-fast batch)."""
    errors: list[str] = []
    fields: dict[str, Any] = {}

    host = _req(env, "APP_HOST")
    if host is None:
        errors.append("APP_HOST: missing")
    else:
        fields["host"] = host

    port_raw = _req(env, "APP_PORT")
    if port_raw is None:
        errors.append("APP_PORT: missing")
    else:
        parsed = _parse_int(port_raw, "APP_PORT")
        if isinstance(parsed, str):
            errors.append(parsed)
        elif parsed < 1 or parsed > 65535:
            errors.append(f"APP_PORT: out of range {parsed}")
        else:
            fields["port"] = parsed

    debug_raw = _req(env, "APP_DEBUG")
    if debug_raw is None:
        fields["debug"] = False  # safe default
    else:
        parsed_b = _parse_bool(debug_raw, "APP_DEBUG")
        if isinstance(parsed_b, str):
            errors.append(parsed_b)
        else:
            fields["debug"] = parsed_b

    level_raw = _req(env, "APP_LOG_LEVEL")
    if level_raw is None:
        fields["log_level"] = "INFO"
    else:
        level = level_raw.strip().upper()
        if level not in _LOG_LEVELS:
            errors.append(f"APP_LOG_LEVEL: expected one of {sorted(_LOG_LEVELS)}, got {level_raw!r}")
        else:
            fields["log_level"] = level

    if errors:
        raise ConfigError(errors)
    return AppConfig(**fields)
