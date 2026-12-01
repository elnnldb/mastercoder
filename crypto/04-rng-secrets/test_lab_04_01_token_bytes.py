from lab_04_01_token_bytes import token_bytes


def test_length_and_unique():
    a, b = token_bytes(32), token_bytes(32)
    assert len(a) == 32 and a != b


def test_rejects_short():
    try:
        token_bytes(8)
        assert False, "expected ValueError"
    except ValueError:
        pass
