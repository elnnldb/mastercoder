"""Lab 14-01 — Authz deny-by-default property

**WHY:** Security tests assert deny-by-default across role×action.
**WORKED EXAMPLE:** unknown action always False.
**HARD MODE:** Rebuild property checker.
"""
from __future__ import annotations
from lab_03_02_rbac_session import Role, Session, authorize, PERMISSIONS

def all_known_actions() -> set[str]:
    out: set[str] = set()
    for perms in PERMISSIONS.values():
        out |= set(perms)
    return out

def deny_by_default_holds(roles: list[Role], actions: list[str]) -> bool:
    for role in roles:
        s = Session("t", role)
        for action in actions:
            expected = action in PERMISSIONS[role]
            if authorize(s, action) != expected:
                return False
            if action not in all_known_actions() and authorize(s, action):
                return False
    return True
