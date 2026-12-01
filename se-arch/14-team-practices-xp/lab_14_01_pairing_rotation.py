"""Lab 14-01 — Pairing rotation

WHY: XP pairing needs fair rotation so knowledge spreads.

WORKED EXAMPLE: round-robin pairs from a team list.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations


def pairs_for_round(people: list[str], round_idx: int) -> list[tuple[str, str]]:
    if len(people) < 2:
        return []
    n = len(people)
    # circle method: fix first, rotate rest
    rest = people[1:]
    r = round_idx % len(rest)
    rotated = rest[r:] + rest[:r]
    circle = [people[0]] + rotated
    out = []
    for i in range(n // 2):
        out.append((circle[i], circle[n - 1 - i]))
    return out


def unique_partners(people: list[str], rounds: int) -> dict[str, set[str]]:
    seen = {p: set() for p in people}
    for r in range(rounds):
        for a, b in pairs_for_round(people, r):
            seen[a].add(b)
            seen[b].add(a)
    return seen
