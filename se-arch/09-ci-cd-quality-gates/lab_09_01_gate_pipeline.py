"""Lab 09-01 — Gate pipeline

WHY: Pipelines are ordered fail-closed stages. One red gate stops the train.

WORKED EXAMPLE: lint → test → security; short-circuit on first failure.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass
from typing import Callable


@dataclass
class StageResult:
    name: str
    ok: bool
    detail: str = ""


def run_pipeline(stages: list[tuple[str, Callable[[], bool]]]) -> list[StageResult]:
    results: list[StageResult] = []
    for name, fn in stages:
        ok = fn()
        results.append(StageResult(name, ok, "pass" if ok else "fail"))
        if not ok:
            break
    return results


def pipeline_passed(results: list[StageResult]) -> bool:
    return bool(results) and all(r.ok for r in results)
