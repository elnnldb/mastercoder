from lab_11_01_const_time_compare import const_time_eq


def test_eq():
    assert const_time_eq(b"abcd", b"abcd")
    assert not const_time_eq(b"abcd", b"abce")
    assert not const_time_eq(b"abc", b"abcd")
