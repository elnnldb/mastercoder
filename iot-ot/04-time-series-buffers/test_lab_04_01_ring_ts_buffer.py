from lab_04_01_ring_ts_buffer import RingTs


def test_ring():
    r = RingTs(3)
    for i in range(4):
        r.add(i, float(i))
    assert r.values() == [1.0, 2.0, 3.0]
