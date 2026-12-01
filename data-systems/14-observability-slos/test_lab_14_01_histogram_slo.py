from lab_14_01_histogram_slo import LatencyHistogram


def test_hist():
    h = LatencyHistogram()
    for x in [5, 6, 7, 8, 50]:
        h.observe(x)
    assert h.meets_slo(60)
    assert not h.meets_slo(40)
