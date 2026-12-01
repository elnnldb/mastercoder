import pytest

from lab_05_02_teaching_hmac_xor import TeachingHmacXorAEAD, fernet_note


def test_seal_open_and_aad():
    box = TeachingHmacXorAEAD(b"k" * 32)
    blob = box.seal(b"secret", aad=b"v1")
    assert box.open(blob, aad=b"v1") == b"secret"
    with pytest.raises(ValueError):
        box.open(blob, aad=b"v2")


def test_tamper_rejected():
    box = TeachingHmacXorAEAD(b"k" * 32)
    blob = bytearray(box.seal(b"x"))
    blob[-1] ^= 0x01
    with pytest.raises(ValueError):
        box.open(bytes(blob))


def test_fernet_note_mentions_cryptography():
    assert "cryptography" in fernet_note()
