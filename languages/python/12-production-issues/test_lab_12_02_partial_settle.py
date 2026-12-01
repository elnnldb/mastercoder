from lab_12_02_partial_settle import settle

def test_settle():
    def fn(x):
        if x == 2:
            raise ValueError("bad")
        return x * 10
    s = settle([1, 2, 3], fn)
    assert s.ok == [10, 30]
    assert len(s.errors) == 1 and s.errors[0][0] == 1
