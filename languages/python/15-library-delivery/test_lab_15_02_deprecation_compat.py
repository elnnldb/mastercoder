import warnings
from lab_15_02_deprecation_compat import old_name, new_name

def test_deprecation():
    assert new_name(1) == 2
    with warnings.catch_warnings(record=True) as w:
        warnings.simplefilter("always")
        assert old_name(1) == 2
        assert any(issubclass(x.category, DeprecationWarning) for x in w)
