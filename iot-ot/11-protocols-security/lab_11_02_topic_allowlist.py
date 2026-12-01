"""Lab 11-02 — MQTT topic allowlist

**WHY:** Allowlists beat reactive filters — devices publish only approved topics.

**WORKED EXAMPLE:** sensors/x/temp allowed; admin/# denied.

**HARD MODE:** Wipe; combine with identity; teach topic ACLs.
"""
from __future__ import annotations

import fnmatch


class TopicAllowlist:
    def __init__(self, patterns: list[str]) -> None:
        self.patterns = patterns

    def allows(self, topic: str) -> bool:
        return any(fnmatch.fnmatchcase(topic, p) for p in self.patterns)
