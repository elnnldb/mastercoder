from lab_03_01_topic_router import topic_match, TopicBus


def test_match():
    assert topic_match("sensors/+/temp", "sensors/a/temp")
    assert not topic_match("sensors/+/temp", "sensors/a/b/temp")
    assert topic_match("sensors/#", "sensors/a/b")


def test_bus_fanout():
    bus = TopicBus()
    got = []
    bus.subscribe("alerts/+", lambda t, p: got.append((t, p)))
    assert bus.publish("alerts/cpu", 90) == 1
    assert bus.publish("other", 1) == 0
    assert got == [("alerts/cpu", 90)]
