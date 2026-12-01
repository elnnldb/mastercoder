from lab_11_02_topic_allowlist import TopicAllowlist


def test_allowlist():
    a = TopicAllowlist(["sensors/*/temp", "sensors/*/humidity"])
    assert a.allows("sensors/line1/temp")
    assert not a.allows("admin/shutdown")
