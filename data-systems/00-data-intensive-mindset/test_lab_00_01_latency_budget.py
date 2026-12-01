from lab_00_01_latency_budget import percentile, within_slo


def test_percentile_basic():
    s = [10, 20, 30, 40, 100]
    assert percentile(s, 50) == 30
    assert percentile(s, 99) == 100
    assert percentile(s, 0) == 10


def test_slo_gate():
    assert within_slo([10, 12, 15, 18, 20], p99_budget_ms=25)
    assert not within_slo([10, 12, 15, 18, 80], p99_budget_ms=25)
