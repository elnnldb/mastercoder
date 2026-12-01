from lab_09_02_ip_throttle import IpThrottle

def test_per_ip():
    t = IpThrottle(1, 0)
    assert t.allow("1.1.1.1", 0)
    assert not t.allow("1.1.1.1", 0)
    assert t.allow("2.2.2.2", 0)
