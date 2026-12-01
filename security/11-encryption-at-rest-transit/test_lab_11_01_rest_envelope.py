from lab_11_01_rest_envelope import seal, open_envelope

def test_roundtrip():
    kek = b"0123456789abcdef"
    env = seal(b"sensitive-data", kek)
    assert open_envelope(env, kek) == b"sensitive-data"
    assert env.ciphertext != b"sensitive-data"
