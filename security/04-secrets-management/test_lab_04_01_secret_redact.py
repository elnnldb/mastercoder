from lab_04_01_secret_redact import redact

def test_bearer():
    assert "***REDACTED***" in redact("Authorization: Bearer supersecret")
    assert "supersecret" not in redact("Authorization: Bearer supersecret")

def test_api_key_and_password():
    assert "leak" not in redact("api_key=leak password=also")
