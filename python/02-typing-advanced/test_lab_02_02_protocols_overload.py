from lab_02_02_protocols_overload import Buffer, ensure_closed, parse

def test_close_and_parse():
    b = Buffer(b"abc")
    assert ensure_closed(b) == 3
    assert b.closed
    assert parse("7") == 7
    assert parse("x", as_type="str") == "x"
