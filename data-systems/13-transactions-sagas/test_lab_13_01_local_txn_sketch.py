from lab_13_01_local_txn_sketch import LocalTxn


def test_txn():
    t = LocalTxn()
    t.begin()
    t.set("a", 1)
    t.rollback()
    assert "a" not in t.data
    t.begin()
    t.set("a", 2)
    t.commit()
    assert t.data["a"] == 2
