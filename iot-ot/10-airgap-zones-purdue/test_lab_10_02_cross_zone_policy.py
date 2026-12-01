from lab_10_02_cross_zone_policy import allowed


def test_policy():
    assert allowed("plc", "hmi")
    assert not allowed("plc", "cloud")
    assert allowed("plc", "cloud", via_broker=True)
