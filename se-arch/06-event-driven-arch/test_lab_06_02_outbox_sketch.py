from lab_06_02_outbox_sketch import Outbox


def test_outbox_drain():
    box = Outbox()
    box.enqueue("t", {"x": 1})
    box.enqueue("t", {"x": 2})
    published = []
    n = box.drain(lambda t, p: published.append((t, p)))
    assert n == 2 and len(published) == 2
    assert box.drain(lambda *_: None) == 0
