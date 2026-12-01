from lab_06_01_unique_nonce import NonceVault


def test_fresh_unique():
    v = NonceVault()
    a, b = v.fresh("k1"), v.fresh("k1")
    assert a != b


def test_remember_detects_reuse():
    v = NonceVault()
    n = v.fresh("k1")
    try:
        v.remember("k1", n)
        assert False
    except ValueError:
        pass
