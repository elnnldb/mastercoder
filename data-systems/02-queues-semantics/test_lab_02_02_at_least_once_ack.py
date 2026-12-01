from lab_02_02_at_least_once_ack import AtLeastOnceQueue


def test_retry_until_ack():
    q: AtLeastOnceQueue[str] = AtLeastOnceQueue()
    q.publish("x")
    fails = {"n": 0}

    def flaky(m: str) -> None:
        fails["n"] += 1
        if fails["n"] < 2:
            raise RuntimeError("temp")

    assert q.deliver(flaky) is False
    assert q.deliver(flaky) is True
    assert q.deliveries == 2
