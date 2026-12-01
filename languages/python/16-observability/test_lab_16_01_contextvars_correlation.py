from lab_16_01_contextvars_correlation import (
    bind_correlation,
    correlation_fields,
    log_fields,
    reset_correlation,
)


def test_bind_and_log_fields():
    tokens = bind_correlation(trace_id="t1", span_id="s1", baggage={"user": "a"})
    try:
        assert correlation_fields() == {
            "trace_id": "t1",
            "span_id": "s1",
            "baggage": {"user": "a"},
        }
        payload = log_fields("order.created", order_id=9)
        assert payload["event"] == "order.created"
        assert payload["order_id"] == 9
        assert payload["trace_id"] == "t1"
        assert payload["span_id"] == "s1"
        assert payload["baggage"] == {"user": "a"}
    finally:
        reset_correlation(tokens)
    assert correlation_fields() == {}


def test_nested_reset():
    outer = bind_correlation(trace_id="outer")
    inner = bind_correlation(trace_id="inner", span_id="s")
    assert correlation_fields()["trace_id"] == "inner"
    reset_correlation(inner)
    assert correlation_fields() == {"trace_id": "outer"}
    reset_correlation(outer)
    assert correlation_fields() == {}
