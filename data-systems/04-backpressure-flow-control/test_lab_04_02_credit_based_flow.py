from lab_04_02_credit_based_flow import CreditWindow


def test_credits():
    w = CreditWindow(2)
    assert w.try_send() and w.try_send()
    assert not w.try_send()
    w.return_credit()
    assert w.try_send()
    assert w.sent == 3
