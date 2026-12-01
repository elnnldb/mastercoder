from lab_15_02_clock_sync_backlog import skew_too_high, backlog_depth


def test_skew_backlog():
    assert skew_too_high(100, 130, 20)
    assert not skew_too_high(100, 110, 20)
    assert backlog_depth(50, 100) == 0.5
