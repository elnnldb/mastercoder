from lab_11_01_authn_tags import DeviceSession


def test_tags():
    s = DeviceSession({"read"})
    assert s.authorize("read")
    assert not s.authorize("write_setpoint")
