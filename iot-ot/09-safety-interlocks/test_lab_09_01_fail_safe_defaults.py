from lab_09_01_fail_safe_defaults import FailSafeOutput


def test_fail_safe():
    o = FailSafeOutput(False)
    assert o.apply(True) is True
    o.fault = True
    assert o.apply(True) is False
