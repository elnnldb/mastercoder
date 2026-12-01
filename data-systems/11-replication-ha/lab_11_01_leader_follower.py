"""Lab 11-01 — Leader / follower replication

**WHY:** Writes hit the leader; followers catch up — lag is the HA tax.

**WORKED EXAMPLE:** write on leader; replicate; follower reads same value.

**HARD MODE:** Wipe; model async lag; teach read-your-writes.
"""
from __future__ import annotations

class Replica:
    def __init__(self, name: str) -> None:
        self.name = name
        self.data: dict[str, str] = {}


class LeaderFollower:
    def __init__(self, leader: Replica, followers: list[Replica]) -> None:
        self.leader = leader
        self.followers = followers

    def write(self, key: str, value: str) -> None:
        self.leader.data[key] = value

    def replicate(self) -> None:
        for f in self.followers:
            f.data = dict(self.leader.data)

    def read(self, key: str, *, from_leader: bool = True) -> str | None:
        src = self.leader if from_leader else self.followers[0]
        return src.data.get(key)
