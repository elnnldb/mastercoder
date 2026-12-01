from lab_02_02_qos_publish import QosClient


def test_qos():
    c = QosClient()
    c.publish(b"a", qos=0, deliver=lambda p: None)
    assert c.pubacks == 0
    c.publish(b"b", qos=1, deliver=lambda p: None, fail_first=True)
    assert c.pubacks == 1
    assert c.inbox.count(b"b") == 1
