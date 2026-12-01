import pytest
from lab_14_01_untrusted_parse import parse_kv, PayloadTooLarge, InvalidPayload

def test_parse_kv():
    assert parse_kv("a=1&b=2") == {"a": "1", "b": "2"}
    with pytest.raises(PayloadTooLarge):
        parse_kv("a=" + ("x" * 300))
    with pytest.raises(InvalidPayload):
        parse_kv("=1")
