"""Lab 03-02 — RBAC + session gate

**WHY:** Authn ≠ authz. Sessions carry identity; RBAC gates actions.
**WORKED EXAMPLE:** viewer cannot delete; admin can.
**HARD MODE:** Rebuild permission matrix blind.
"""
from __future__ import annotations
from dataclasses import dataclass
from enum import Enum

class Role(str, Enum):
    VIEWER = "viewer"
    EDITOR = "editor"
    ADMIN = "admin"

PERMISSIONS: dict[Role, frozenset[str]] = {
    Role.VIEWER: frozenset({"read"}),
    Role.EDITOR: frozenset({"read", "write"}),
    Role.ADMIN: frozenset({"read", "write", "delete", "admin"}),
}

@dataclass
class Session:
    user_id: str
    role: Role
    active: bool = True

def authorize(session: Session, action: str) -> bool:
    if not session.active:
        return False
    return action in PERMISSIONS.get(session.role, frozenset())
