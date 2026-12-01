from lab_03_02_rbac_session import Role
from lab_14_01_authz_property import deny_by_default_holds, all_known_actions

def test_property():
    actions = sorted(all_known_actions() | {"launch_nukes", "unknown"})
    assert deny_by_default_holds(list(Role), actions)
