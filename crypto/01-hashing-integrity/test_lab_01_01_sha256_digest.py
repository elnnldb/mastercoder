from lab_01_01_sha256_digest import digests_equal, sha256_hex


def test_nist_abc():
    # FIPS 180-4 example
    assert sha256_hex(b"abc") == (
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    )


def test_integrity_detects_change():
    assert digests_equal(b"same", b"same")
    assert not digests_equal(b"same", b"samx")
