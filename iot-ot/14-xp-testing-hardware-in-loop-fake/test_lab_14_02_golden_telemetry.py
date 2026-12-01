from lab_14_02_golden_telemetry import encode_telemetry, decode_telemetry


GOLDEN = b'{"temp":21.5,"ts":100}'


def test_golden():
    sample = {"ts": 100, "temp": 21.5}
    assert encode_telemetry(sample) == GOLDEN
    assert decode_telemetry(GOLDEN) == sample
