from lab_13_01_log_redact import redact_obj

def test_nested():
    raw = {"user": "a", "password": "x", "meta": {"token": "t", "ok": 1}}
    out = redact_obj(raw)
    assert out["password"] == "***"
    assert out["meta"]["token"] == "***"
    assert out["meta"]["ok"] == 1
    assert out["user"] == "a"
