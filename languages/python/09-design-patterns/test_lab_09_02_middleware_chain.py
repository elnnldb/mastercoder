from lab_09_02_middleware_chain import apply_middleware, add_request_id, uppercase_body, echo_handler

def test_middleware():
    h = apply_middleware(echo_handler, add_request_id, uppercase_body)
    assert h({"body": "hi"}) == {"ok": True, "echo": "HI", "request_id": "req-1"}
