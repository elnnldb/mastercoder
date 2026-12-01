from lab_03_01_custom_iterator import Countdown, RangePair

def test_countdown_reusable():
    c = Countdown(3)
    assert list(c) == [3, 2, 1]
    assert list(c) == [3, 2, 1]

def test_range_pair():
    assert list(RangePair(2)) == [(0, 1), (1, 2)]
