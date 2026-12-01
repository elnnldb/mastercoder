from lab_12_01_threshold_alarm import HysteresisAlarm


def test_hysteresis():
    a = HysteresisAlarm(80, 70)
    assert not a.update(79)
    assert a.update(80)
    assert a.update(75)
    assert not a.update(70)
