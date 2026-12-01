import pytest
from lab_07_01_modbus_adu_build import build_read_holding
from lab_07_02_modbus_adu_parse import parse_read_holding


def test_parse():
    frame = build_read_holding(1, 10, 3)
    req = parse_read_holding(frame)
    assert req.slave == 1 and req.address == 10 and req.quantity == 3
    bad = bytearray(frame)
    bad[-1] ^= 0xFF
    with pytest.raises(ValueError):
        parse_read_holding(bytes(bad))
