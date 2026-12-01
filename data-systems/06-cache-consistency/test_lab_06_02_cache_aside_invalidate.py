from lab_06_02_cache_aside_invalidate import CacheAside


def test_invalidate():
    c: CacheAside[str, int] = CacheAside()
    c.store["a"] = 1
    assert c.get("a") == 1
    assert c.loads == 1
    c.write("a", 2)
    assert "a" not in c.cache
    assert c.get("a") == 2
    assert c.loads == 2
