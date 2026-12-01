"""Lab 06-01 — I/O image table

**WHY:** PLCs work on an I/O image: sample inputs, compute, write outputs — not continuous wires.

**WORKED EXAMPLE:** set input bits; read image; write outputs.

**HARD MODE:** Wipe; add forced values; teach scan vs interrupt I/O.
"""
from __future__ import annotations

class IoImage:
    def __init__(self, n_in: int, n_out: int) -> None:
        self.inputs = [False] * n_in
        self.outputs = [False] * n_out

    def sample_inputs(self, physical: list[bool]) -> None:
        self.inputs = list(physical)

    def write_outputs(self) -> list[bool]:
        return list(self.outputs)
