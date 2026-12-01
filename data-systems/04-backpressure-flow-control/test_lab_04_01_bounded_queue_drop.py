from lab_04_01_bounded_queue_drop import BoundedDropOldest


def test_drop_oldest():
    q: BoundedDropOldest[int] = BoundedDropOldest(2)
    q.push(1)
    q.push(2)
    q.push(3)
    assert len(q) == 2
    assert q.dropped == 1
    assert q.pop() == 2
    assert q.pop() == 3
