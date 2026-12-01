import pytest
from lab_14_02_reject_malformed import validate_username, ValidationError

@pytest.mark.parametrize("bad", ["", "a"*33, "bob\x00", "bob!", "x y"])
def test_reject(bad):
    with pytest.raises(ValidationError):
        validate_username(bad)

def test_ok():
    assert validate_username("Alice1") == "Alice1"
