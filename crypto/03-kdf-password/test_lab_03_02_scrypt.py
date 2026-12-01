from lab_03_02_scrypt import scrypt_derive, verify_scrypt


def test_scrypt_round_verify():
    # Tiny N for fast CI — NOT FOR PROD
    salt = b"scrypt-salt-16.."
    dk = scrypt_derive("pw", salt, n=2**10, r=8, p=1)
    assert len(dk) == 32
    assert verify_scrypt("pw", salt, dk, n=2**10, r=8, p=1)
    assert not verify_scrypt("no", salt, dk, n=2**10, r=8, p=1)
