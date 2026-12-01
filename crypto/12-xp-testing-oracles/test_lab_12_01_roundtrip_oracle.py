from lab_12_01_roundtrip_oracle import roundtrip_property


def test_roundtrip_samples():
    for msg in [b"", b"a", b"hello", b"x" * 1000]:
        assert roundtrip_property(msg, aad=b"ctx")
