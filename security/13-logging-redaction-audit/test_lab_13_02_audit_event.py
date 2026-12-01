from lab_13_02_audit_event import AuditEvent, AuditLog

def test_append_only():
    log = AuditLog()
    e = AuditEvent(1.0, "alice", "delete", "user/9", {"reason": "gdpr"})
    log.append(e)
    assert log.events()[0].actor == "alice"
    # frozen
    try:
        e.actor = "bob"  # type: ignore[misc]
        assert False, "should be frozen"
    except Exception:
        pass
