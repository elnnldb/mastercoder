"""Lab 07-01 — Build Modbus ADU (educational)

**WHY:** Educational Modbus ADU: address + PDU + CRC16. For learning framing — not attacking ICS.

**WORKED EXAMPLE:** read holding registers request bytes match known pattern.

**HARD MODE:** Wipe; document field sizes; never use against systems without authorization.
"""
from __future__ import annotations

import struct


def crc16_modbus(data: bytes) -> int:
    crc = 0xFFFF
    for b in data:
        crc ^= b
        for _ in range(8):
            if crc & 1:
                crc = (crc >> 1) ^ 0xA001
            else:
                crc >>= 1
    return crc & 0xFFFF


def build_read_holding(slave: int, address: int, quantity: int) -> bytes:
    """FC03 request ADU (educational)."""
    pdu = struct.pack(">BHH", 0x03, address, quantity)
    adu = bytes([slave]) + pdu
    crc = crc16_modbus(adu)
    return adu + struct.pack("<H", crc)
