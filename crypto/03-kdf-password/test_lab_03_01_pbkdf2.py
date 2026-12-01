from lab_03_01_pbkdf2 import pbkdf2_sha256, verify_password


def test_stable_and_verify():
    salt = b"salty-salt-16b."
    dk = pbkdf2_sha256("correct horse", salt, iterations=10_000)
    assert len(dk) == 32
    assert verify_password("correct horse", salt, dk, iterations=10_000)
    assert not verify_password("wrong", salt, dk, iterations=10_000)
