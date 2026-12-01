from lab_05_02_teaching_hmac_xor import TeachingHmacXorAEAD
from lab_15_01_envelope_wrap import FakeKMS, envelope_seal


def test_envelope_roundtrip():
    kms = FakeKMS(b"K" * 32)
    wrapped, ct = envelope_seal(kms, b"vault-data")
    dek = kms.unwrap_dek(wrapped)
    box = TeachingHmacXorAEAD(dek)
    assert box.open(ct, aad=b"data") == b"vault-data"
