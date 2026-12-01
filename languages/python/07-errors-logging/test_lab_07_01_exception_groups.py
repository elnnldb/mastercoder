import pytest
from lab_07_01_exception_groups import wrap_cause, gather_errors, DomainError

def test_cause_and_group():
    with pytest.raises(DomainError) as ei:
        wrap_cause("x", {})
    assert isinstance(ei.value.__cause__, KeyError)

    with pytest.raises(ExceptionGroup):
        gather_errors([lambda: 1, lambda: (_ for _ in ()).throw(ValueError("x"))])
