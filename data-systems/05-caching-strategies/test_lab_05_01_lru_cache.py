from lab_05_01_lru_cache import LRUCache


def test_lru():
    c: LRUCache[str, int] = LRUCache(2)
    c.put("a", 1)
    c.put("b", 2)
    c.put("c", 3)
    assert c.get("a") is None
    assert c.get("b") == 2
    c.put("d", 4)
    assert c.get("c") is None
    assert c.get("b") == 2
