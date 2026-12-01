"""Lab 12-01 — Tradeoff matrix

WHY: Architecture is multi-criteria. Score options against weighted axes.

WORKED EXAMPLE: latency/cost/complexity matrix for cache choices.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass


@dataclass(frozen=True)
class OptionScore:
    name: str
    scores: dict[str, float]  # axis → 0..10


def weighted_total(opt: OptionScore, weights: dict[str, float]) -> float:
    total = 0.0
    for axis, w in weights.items():
        total += w * opt.scores.get(axis, 0.0)
    return total


def rank(options: list[OptionScore], weights: dict[str, float]) -> list[str]:
    return [o.name for o in sorted(options, key=lambda o: -weighted_total(o, weights))]
