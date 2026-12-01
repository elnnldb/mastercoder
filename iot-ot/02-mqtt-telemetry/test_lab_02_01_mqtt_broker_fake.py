from lab_02_01_mqtt_broker_fake import FakeMqttBroker


def test_broker():
    b = FakeMqttBroker()
    got = []
    b.subscribe("t/1", lambda t, p: got.append(p))
    assert b.publish("t/1", b"hi") == 1
    assert got == [b"hi"]
    b.publish("t/1", b"r", retain=True)
    got2 = []
    b.subscribe("t/1", lambda t, p: got2.append(p))
    assert got2 == [b"r"]
