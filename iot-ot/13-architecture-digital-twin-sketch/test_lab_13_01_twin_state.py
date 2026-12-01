from lab_13_01_twin_state import Twin


def test_twin():
    t = Twin("d1")
    t.update_reported(temp=22, online=True)
    assert t.snapshot() == {"temp": 22, "online": True}
