from lab_10_01_coalesce_access import transactions_for_warp


def test_coalesced():
    assert transactions_for_warp(0, 1) == 1


def test_strided():
    assert transactions_for_warp(0, 32) >= 8
