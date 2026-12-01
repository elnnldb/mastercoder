from lab_12_02_retention_window import Record, expired, action_for

def test_retention():
    r = Record(created_ts=0, retention_days=1)
    assert not expired(r, 100)
    assert expired(r, 86400)
    assert action_for(r, 86400) == "delete_or_anonymize"
