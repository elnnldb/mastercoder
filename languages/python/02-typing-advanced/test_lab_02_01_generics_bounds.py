import pytest
from lab_02_01_generics_bounds import Stack, first_nonzero

def test_stack():
    s: Stack[int] = Stack()
    s.push(1); s.push(2)
    assert s.pop() == 2
    assert len(s) == 1

def test_first_nonzero():
    assert first_nonzero([0, 0, 3]) == 3
    with pytest.raises(ValueError):
        first_nonzero([0, 0])
