from lab_10_02_error_budget import error_budget, remaining_budget, freeze_releases


def test_budget():
    assert abs(error_budget(0.999) - 0.001) < 1e-12
    assert remaining_budget(0.999, 0.0004) > 0
    assert freeze_releases(0.999, 0.0015)
