import pytest
from lab_16_02_counters_timers import Metrics


def test_counter_and_timer():
    m = Metrics()
    m.counter("http_requests").inc(labels={"status": "200"})
    m.counter("http_requests").inc(2, labels={"status": "500"})
    m.timer("http_latency").observe(12.5, labels={"route": "/pay"})
    m.timer("http_latency").observe(7.5, labels={"route": "/pay"})

    assert m.counter("http_requests").get(labels={"status": "200"}) == 1.0
    assert m.counter("http_requests").get(labels={"status": "500"}) == 2.0
    assert m.timer("http_latency").count(labels={"route": "/pay"}) == 2
    assert m.timer("http_latency").sum_ms(labels={"route": "/pay"}) == 20.0

    snap = m.snapshot()
    assert snap["http_requests"] == [
        {"labels": {"status": "200"}, "value": 1.0},
        {"labels": {"status": "500"}, "value": 2.0},
    ]
    assert snap["http_latency"] == [
        {"labels": {"route": "/pay"}, "count": 2, "sum_ms": 20.0},
    ]


def test_counter_rejects_negative():
    m = Metrics()
    with pytest.raises(ValueError):
        m.counter("x").inc(-1)
