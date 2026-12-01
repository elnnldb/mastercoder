import pytest
from lab_05_01_bounded_copy import bounded_copy, safe_slice, BoundsError

def test_copy_ok():
    dst = bytearray(8)
    assert bounded_copy(dst, b"hi") == 2
    assert dst[:2] == b"hi"

def test_reject_oversize():
    with pytest.raises(BoundsError):
        bounded_copy(bytearray(2), b"abcd")

def test_safe_slice():
    assert safe_slice(b"abcdef", 2, 3) == b"cde"
    with pytest.raises(BoundsError):
        safe_slice(b"ab", 1, 5)
