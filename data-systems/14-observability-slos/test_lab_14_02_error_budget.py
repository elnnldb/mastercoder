from lab_14_02_error_budget import ErrorBudget


def test_budget():
    b = ErrorBudget(0.99)
    for _ in range(980):
        b.record(True)
    for _ in range(20):
        b.record(False)
    assert b.burned()
    assert b.availability == 0.98
