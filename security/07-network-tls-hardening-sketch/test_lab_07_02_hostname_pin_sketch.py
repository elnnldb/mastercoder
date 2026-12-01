from lab_07_02_hostname_pin_sketch import hostname_matches

def test_exact():
    assert hostname_matches("api.example.com", "api.example.com")
    assert not hostname_matches("api.example.com", "evil.com")

def test_wildcard():
    assert hostname_matches("*.example.com", "api.example.com")
    assert not hostname_matches("*.example.com", "a.b.example.com")
    assert not hostname_matches("*.example.com", "example.com")
