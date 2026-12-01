from lab_10_02_bank_conflict_sim import bank_of, conflict_degree


def test_no_conflict():
    idx = list(range(32))
    assert conflict_degree(idx) == 1


def test_broadcast_ok_degree():
    # all same index → same bank but broadcast; still degree 32 in naive model
    assert bank_of(0) == bank_of(32)
    assert conflict_degree([0, 32, 64]) == 3
