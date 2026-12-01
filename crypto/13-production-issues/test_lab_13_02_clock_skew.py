import pytest

from lab_13_02_clock_skew import in_validity, require_csprng


def test_skew_window():
    assert in_validity(1000, 1000, 2000, skew=60)
    assert in_validity(950, 1000, 2000, skew=60)
    assert not in_validity(900, 1000, 2000, skew=60)
    assert not in_validity(2100, 1000, 2000, skew=60)


def test_csprng_ok_and_fail_closed():
    assert len(require_csprng()) == 32

    def boom(_n):
        raise OSError("entropy starved")

    with pytest.raises(RuntimeError, match="CSPRNG"):
        require_csprng(probe=boom)
