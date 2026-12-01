from lab_02_01_at_most_once import AtMostOnceQueue


def test_loss_on_failure():
    q: AtMostOnceQueue[str] = AtMostOnceQueue()
    q.publish("a")
    q.publish("b")

    def boom(m: str) -> None:
        raise RuntimeError("down")

    q.deliver_once(boom)
    assert q.lost == 1
    got = []
    q.deliver_once(got.append)
    assert got == ["b"]
