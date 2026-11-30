from lab_00_02_repr_str_format import User, summarize_users

def test_repr_str_format():
    u = User(1, "Ada", "ada@ex.com")
    assert "user_id=1" in repr(u)
    assert str(u) == "Ada"
    assert format(u, "short") == "Ada#1"
    assert "ada@ex.com" in format(u, "full")

def test_summarize():
    s = summarize_users([User(1, "Ada")])
    assert s.startswith("[User(")
