"""Lab 07-02 — Parse Modbus ADU (educational)

**WHY:** Parsing validates CRC and extracts function fields — defensive understanding of the wire.

**WORKED EXAMPLE:** round-trip build→parse; bad CRC rejected.

**HARD MODE:** Wipe; handle exception responses; educational only.
"""
from __future__ import annotations

import struct
from dataclasses import dataclass

from lab_07_01_modbus_adu_build import crc16_modbus


@dataclass(frozen=True)
class ReadHoldingReq:
    slave: int
    address: int
    quantity: int


def parse_read_holding(frame: bytes) -> ReadHoldingReq:
    if len(frame) < 8:
        raise ValueError("short frame")
    body, crc_bytes = frame[:-2], frame[-2:]
    if crc16_modbus(body) != int.from_bytes(crc_bytes, "little"):
        raise ValueError("bad crc")
    slave = body[0]
    fc, address, quantity = struct.unpack(">BHH", body[1:6])
    if fc != 0x03:
        raise ValueError("not fc03")
    return ReadHoldingReq(slave, address, quantity)
