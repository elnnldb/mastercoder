from lab_07_01_modbus_adu_build import build_read_holding, crc16_modbus


def test_build():
    frame = build_read_holding(1, 0, 2)
    assert frame[0] == 1
    assert frame[1] == 0x03
    assert crc16_modbus(frame[:-2]) == int.from_bytes(frame[-2:], "little")
