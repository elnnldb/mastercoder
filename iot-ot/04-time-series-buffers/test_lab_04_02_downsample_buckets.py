from lab_04_02_downsample_buckets import downsample_avg


def test_downsample():
    pts = [(0, 1.0), (5, 3.0), (10, 10.0)]
    assert downsample_avg(pts, 10) == [(0, 2.0), (10, 10.0)]
