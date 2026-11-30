from lab_07_02_structured_logging import bind_request_id, reset_request_id, log_event

def test_bind():
    tok = bind_request_id("r-9")
    try:
        assert log_event("login", user="a") == {"event": "login", "user": "a", "request_id": "r-9"}
    finally:
        reset_request_id(tok)
