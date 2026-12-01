from lab_04_02_urlsafe_secret import looks_urlsafe, urlsafe_secret


def test_urlsafe():
    s = urlsafe_secret(32)
    assert looks_urlsafe(s)
    assert len(s) >= 32  # encoding expands
