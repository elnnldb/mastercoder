"""Interface lab — uses teaching backend from 05-02 for a concrete instance."""
from lab_05_01_aead_interface import roundtrip
from lab_05_02_teaching_hmac_xor import TeachingHmacXorAEAD


def test_roundtrip_via_interface():
    box = TeachingHmacXorAEAD(key=b"0" * 32)
    assert roundtrip(box, b"hello", aad=b"hdr") == b"hello"
