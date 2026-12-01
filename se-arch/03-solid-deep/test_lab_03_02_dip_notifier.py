from lab_03_02_dip_notifier import EmailNotifier, SmsNotifier, Checkout


def test_email_notifier():
    n = EmailNotifier()
    Checkout(n).complete("a@b.co", "o9")
    assert n.sent == [("a@b.co", "order o9 placed")]


def test_sms_swap():
    n = SmsNotifier()
    Checkout(n).complete("+1", "o9")
    assert n.sent[0][1].startswith("SMS:")
