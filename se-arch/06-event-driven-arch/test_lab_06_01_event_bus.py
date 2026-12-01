from lab_06_01_event_bus import EventBus


def test_fanout():
    bus = EventBus()
    seen: list[str] = []
    bus.subscribe("OrderPlaced", lambda p: seen.append("a:" + p["id"]))
    bus.subscribe("OrderPlaced", lambda p: seen.append("b:" + p["id"]))
    assert bus.publish("OrderPlaced", {"id": "1"}) == 2
    assert seen == ["a:1", "b:1"]
    assert bus.publish("Other", {}) == 0
