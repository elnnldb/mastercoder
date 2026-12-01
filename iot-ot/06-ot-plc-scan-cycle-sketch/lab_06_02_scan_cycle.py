"""Lab 06-02 — Scan cycle execute

**WHY:** Scan cycle: read → logic → write. Overrun means logic took longer than period.

**WORKED EXAMPLE:** AND of inputs drives output; detect overrun when elapsed > period.

**HARD MODE:** Wipe; add watchdog; teach deterministic scan time.
"""
from __future__ import annotations

from lab_06_01_io_image import IoImage


def scan_once(img: IoImage, physical_in: list[bool], *, period_ms: int, elapsed_ms: int) -> bool:
    """Run one scan. Return True if overrun."""
    img.sample_inputs(physical_in)
    # toy logic: out0 = in0 AND in1
    img.outputs[0] = bool(img.inputs[0] and img.inputs[1])
    img.write_outputs()
    return elapsed_ms > period_ms
