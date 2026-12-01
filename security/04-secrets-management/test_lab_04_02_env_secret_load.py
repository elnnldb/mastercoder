import pytest
from lab_04_02_env_secret_load import load_secret, SecretLoadError

def test_load_ok():
    s = load_secret("API_KEY", {"API_KEY": "abc123"})
    assert s.value == "abc123"
    assert "abc123" not in repr(s)
    assert str(s) == "***"

def test_missing():
    with pytest.raises(SecretLoadError) as ei:
        load_secret("API_KEY", {})
    assert "abc" not in str(ei.value)
