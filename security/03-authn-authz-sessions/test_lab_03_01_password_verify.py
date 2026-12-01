from lab_03_01_password_verify import hash_password, verify_password

def test_roundtrip():
    salt, digest = hash_password("correct horse")
    assert verify_password("correct horse", salt, digest)
    assert not verify_password("wrong", salt, digest)

def test_deterministic_with_salt():
    salt = b"0123456789abcdef"
    _, d1 = hash_password("x", salt=salt)
    _, d2 = hash_password("x", salt=salt)
    assert d1 == d2
