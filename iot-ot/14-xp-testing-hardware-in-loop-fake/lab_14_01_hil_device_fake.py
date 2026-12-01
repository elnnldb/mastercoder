"""Lab 14-01 — HIL device fake

**WHY:** Hardware-in-loop fakes let firmware logic run without silicon — inject I/O.

**WORKED EXAMPLE:** set input; tick controller; observe output.

**HARD MODE:** Wipe; add timing jitter; teach contract tests vs HIL.
"""
from __future__ import annotations

class HilDevice:
    def __init__(self) -> None:
        self.inputs = {"btn": False}
        self.outputs = {"lamp": False}

    def set_input(self, name: str, value: bool) -> None:
        self.inputs[name] = value

    def tick(self) -> None:
        # toy controller under test
        self.outputs["lamp"] = self.inputs["btn"]
