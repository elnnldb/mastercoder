"""Lab 13-02 — Console entry points sketch

**WHY:** Libraries ship CLIs via entry points. Parsing + exit codes
belong at the edge, not in the core.

**WORKED EXAMPLE:** main(["greet","Ada"]) → exit 0 + message.

**HARD MODE:** Add --json output mode without polluting core.
"""
from __future__ import annotations
from dataclasses import dataclass


@dataclass
class CliResult:
    exit_code: int
    message: str


def greet(name: str) -> str:
    return f"Hello, {name}!"


def main(argv: list[str]) -> CliResult:
    if not argv or argv[0] in ("-h", "--help"):
        return CliResult(0, "usage: greet <name>")
    if argv[0] != "greet" or len(argv) != 2:
        return CliResult(2, "usage: greet <name>")
    return CliResult(0, greet(argv[1]))
