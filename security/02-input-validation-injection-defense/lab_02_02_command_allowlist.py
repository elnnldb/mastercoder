"""Lab 02-02 — Command-arg allowlist defense

**WHY:** Shelling out with user strings is dangerous; allowlist argv tokens.
**WORKED EXAMPLE:** Only `convert` with `--resize` and numeric size.
**HARD MODE:** Rebuild argv builder; no shell=True ever.
DEFENSIVE ONLY.
"""
from __future__ import annotations
import re
from dataclasses import dataclass

SAFE_BINARIES = frozenset({"convert", "identify"})
SIZE_RE = re.compile(r"^\d{1,5}x\d{1,5}$")

@dataclass(frozen=True)
class SafeArgv:
    argv: tuple[str, ...]

class CommandDefenseError(ValueError):
    pass

def build_resize_argv(binary: str, size: str, src: str, dst: str) -> SafeArgv:
    if binary not in SAFE_BINARIES:
        raise CommandDefenseError("binary not allowlisted")
    if not SIZE_RE.match(size):
        raise CommandDefenseError("size not allowlisted")
    for path in (src, dst):
        if path.startswith("-") or "/" not in path and ".." in path:
            raise CommandDefenseError("suspicious path")
        if any(c in path for c in (";", "|", "&", "`", "$", "\n")):
            raise CommandDefenseError("metachar in path")
    return SafeArgv((binary, src, "-resize", size, dst))
