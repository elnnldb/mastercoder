"""Lab 13-01 — Semver parsing & bump

**WHY:** Broken semver at publish time is a supply-chain footgun.
Parse + bump must be strict.

**WORKED EXAMPLE:** parse 1.2.3; bump_minor → 1.3.0.

**HARD MODE:** Support pre-release/build metadata.
"""
from __future__ import annotations
from dataclasses import dataclass
import re

_SEMVER = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")


@dataclass(frozen=True)
class Version:
    major: int
    minor: int
    patch: int

    def __str__(self) -> str:
        return f"{self.major}.{self.minor}.{self.patch}"


def parse_version(text: str) -> Version:
    m = _SEMVER.match(text.strip())
    if not m:
        raise ValueError(f"invalid semver: {text!r}")
    return Version(int(m.group(1)), int(m.group(2)), int(m.group(3)))


def bump(version: Version, part: str) -> Version:
    if part == "major":
        return Version(version.major + 1, 0, 0)
    if part == "minor":
        return Version(version.major, version.minor + 1, 0)
    if part == "patch":
        return Version(version.major, version.minor, version.patch + 1)
    raise ValueError(f"unknown part: {part}")
