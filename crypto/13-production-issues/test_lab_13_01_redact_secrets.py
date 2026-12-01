from lab_13_01_redact_secrets import redact


def test_redact_nested():
    data = {"user": "a", "token": "sekrit", "meta": {"api_key": "x", "ok": 1}}
    assert redact(data) == {"user": "a", "token": "***", "meta": {"api_key": "***", "ok": 1}}
