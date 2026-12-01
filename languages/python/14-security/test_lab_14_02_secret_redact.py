from lab_14_02_secret_redact import redact

def test_redact():
    assert redact({"user": "a", "password": "secret", "nested": {"token": "t"}}) == {
        "user": "a", "password": "***", "nested": {"token": "***"}
    }
