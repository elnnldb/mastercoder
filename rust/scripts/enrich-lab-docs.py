#!/usr/bin/env python3
"""Insert WHY / WORKED EXAMPLE / HARD MODE into rustmaster lab module docs."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HARD_MODE = "After green, delete bodies, re-implement blind in 48h."


def lab_id(path: Path) -> str:
    m = re.search(r"lab_(\d+)_(\d+)", path.name)
    return f"{m.group(1)}-{m.group(2)}" if m else ""


def collect_why(existing_lines: list[str]) -> str:
    chunks: list[str] = []
    for line in existing_lines:
        s = line.strip()
        if not s or s.startswith("#") or "Learn the hard way" in s or s.startswith("**"):
            continue
        chunks.append(s)
        if len(chunks) >= 4:
            break
    text = " ".join(chunks).strip()
    if len(text) > 500:
        text = text[:497] + "..."
    return text or "This skill shows up daily in production Rust — skipping it becomes expensive debugging."


def worked_example(text: str, lid: str) -> str:
    for pat in (
        r"assert_eq!\(([^;\n]{5,100})\)",
        r"assert!\(([^;\n]{5,100})\)",
    ):
        m = re.search(pat, text)
        if m:
            return f"See lab {lid}: `{m.group(1).strip()}` must hold when you run `cargo test`."
    return f"Run `cargo test -p m{lid.split('-')[0]}_*` (or `./scripts/run-lab.sh {lid}`) and treat failing assertions as your spec."


def enrich(path: Path) -> bool:
    raw = path.read_text()
    if "HARD MODE:" in raw:
        return False

    lines = raw.splitlines()
    if not lines or not lines[0].startswith("//!"):
        return False

    lid = lab_id(path)
    body_start = 1
    existing_body: list[str] = []
    for i in range(1, len(lines)):
        if lines[i].startswith("//!"):
            existing_body.append(lines[i][3:].strip())
            body_start = i + 1
        elif lines[i].strip() == "":
            body_start = i + 1
            break
        else:
            break

    why = collect_why(existing_body)
    worked = worked_example(raw, lid)
    block = [
        "//!",
        f"//! **WHY:** {why}",
        "//!",
        f"//! **WORKED EXAMPLE:** {worked}",
        "//!",
        f"//! **HARD MODE:** {HARD_MODE}",
    ]

    new_lines = [lines[0], *block, *lines[body_start:]]
    path.write_text("\n".join(new_lines) + ("\n" if raw.endswith("\n") else ""))
    return True


def main() -> int:
    changed = sum(1 for p in sorted(ROOT.glob("**/src/lab_*.rs")) if enrich(p))
    print(f"enriched {changed} lab files under {ROOT}")
    return 0


if __name__ == "__main__":
    sys.exit(main())