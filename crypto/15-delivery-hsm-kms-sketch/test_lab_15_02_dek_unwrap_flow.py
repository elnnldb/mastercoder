import pytest
from lab_15_01_envelope_wrap import FakeKMS, envelope_seal
from lab_15_02_dek_unwrap_flow import envelope_open


def test_open_and_fail_closed():
    kms = FakeKMS(b"K" * 32)
    wrapped, ct = envelope_seal(kms, b"x")
    assert envelope_open(kms, wrapped, ct) == b"x"
    bad = bytearray(wrapped)
    bad[-1] ^= 1
    with pytest.raises(ValueError):
        envelope_open(kms, bytes(bad), ct)
