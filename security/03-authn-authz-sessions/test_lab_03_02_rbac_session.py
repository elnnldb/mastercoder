from lab_03_02_rbac_session import Role, Session, authorize

def test_viewer_read_only():
    s = Session("u1", Role.VIEWER)
    assert authorize(s, "read")
    assert not authorize(s, "delete")

def test_admin_and_inactive():
    s = Session("u2", Role.ADMIN)
    assert authorize(s, "delete")
    s.active = False
    assert not authorize(s, "read")
