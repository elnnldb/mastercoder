from lab_17_02_migration_dual_write import DualWriteStore


def test_dual_write():
    s = DualWriteStore()
    s.write("k", "v")
    assert s.read("k") == "v"
    s.read_new = True
    assert s.read("k") == "v"
    assert s.old["k"] == s.new["k"]
