from lab_07_02_content_negotiation import negotiate


def test_prefer_json():
    assert negotiate("text/plain;q=0.5, application/json") == "application/json"


def test_star():
    assert negotiate("*/*") == "application/json"


def test_none():
    assert negotiate("image/png") is None
