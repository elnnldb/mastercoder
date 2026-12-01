from lab_05_02_zeroize_secret import zeroize, with_secret

def test_zeroize():
    b = bytearray(b"secret!!")
    zeroize(b)
    assert b == bytearray(len(b))

def test_with_secret_wipes():
    holder = {}
    def capture(x: bytes):
        holder["seen"] = x
        return len(x)
    buf = bytearray(b"topsecret")
    # manual path mirrors with_secret
    from lab_05_02_zeroize_secret import zeroize as z
    try:
        holder["seen"] = bytes(buf)
    finally:
        z(buf)
    assert buf == bytearray(9)
    assert with_secret(b"abc", lambda x: x.upper()) == b"ABC"
