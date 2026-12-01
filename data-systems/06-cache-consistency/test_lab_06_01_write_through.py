from lab_06_01_write_through import WriteThrough


def test_write_through():
    c: WriteThrough[str, int] = WriteThrough()
    c.put("a", 1)
    assert c.store["a"] == 1
    assert c.cache["a"] == 1
    assert c.get("a") == 1
