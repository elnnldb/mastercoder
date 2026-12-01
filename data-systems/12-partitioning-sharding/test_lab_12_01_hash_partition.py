from lab_12_01_hash_partition import HashPartitioner, shard_for


def test_hash_partition():
    p = HashPartitioner(4)
    i = p.put("user:1", "a")
    assert 0 <= i < 4
    assert p.get("user:1") == "a"
    assert shard_for("user:1", 4) == i
