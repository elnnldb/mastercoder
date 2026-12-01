from lab_16_01_audit_trail import AuditTrail, AuditEvent


def test_audit():
    a = AuditTrail()
    a.append(AuditEvent(1, "eng", "setpoint", "rpm=1000"))
    a.append(AuditEvent(2, "eng", "ack_alarm", "A1"))
    assert [e.action for e in a.list()] == ["setpoint", "ack_alarm"]
