from lab_12_02_consistent_hash_ring import HashRing


def test_ring():
    r = HashRing()
    r.add_node("n1")
    r.add_node("n2")
    o1 = r.owner("key-a")
    assert o1 in {"n1", "n2"}
    r.add_node("n3")
    assert r.owner("key-a") in {"n1", "n2", "n3"}
