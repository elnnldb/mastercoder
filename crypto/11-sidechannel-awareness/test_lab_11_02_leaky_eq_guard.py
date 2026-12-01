from lab_11_02_leaky_eq_guard import CompareKind, classify_compare


def test_flags_mac_eq():
    assert classify_compare("==", "mac", "expected") == CompareKind.UNSAFE
    assert classify_compare("compare_digest", "mac", "expected") == CompareKind.SAFE
