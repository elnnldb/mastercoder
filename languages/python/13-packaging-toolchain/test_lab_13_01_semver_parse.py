import pytest
from lab_13_01_semver_parse import parse_version, bump

def test_semver():
    v = parse_version("1.2.3")
    assert str(bump(v, "minor")) == "1.3.0"
    with pytest.raises(ValueError):
        parse_version("1.2")
