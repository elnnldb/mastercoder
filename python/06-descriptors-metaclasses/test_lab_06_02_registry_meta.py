from lab_06_02_registry_meta import dispatch
import pytest

def test_dispatch():
    assert dispatch("ping", "x") == "pong:x"
    assert dispatch("echo", "hi") == "hi"
    with pytest.raises(KeyError):
        dispatch("nope", "")
