from lab_00_02_throughput_capacity import littles_law, fits_capacity


def test_littles_law():
    assert littles_law(100, 0.05) == 5.0


def test_capacity():
    assert fits_capacity(arrival_rate=100, avg_latency_s=0.05, max_inflight=8)
    assert not fits_capacity(arrival_rate=100, avg_latency_s=0.2, max_inflight=8)
