"""Lab 08-02 — Browse + read sketch

**WHY:** Clients browse children then read variable values — the OPC UA interaction loop.

**WORKED EXAMPLE:** browse folder → child ids; read returns value.

**HARD MODE:** Wipe; add subscriptions sketch; teach monitored items.
"""
from __future__ import annotations

from lab_08_01_address_space import AddressSpace


def browse(space: AddressSpace, node_id: str) -> list[str]:
    return list(space.nodes[node_id].children)


def read_value(space: AddressSpace, node_id: str):
    node = space.nodes[node_id]
    if node.node_class != "Variable":
        raise ValueError("not a variable")
    return node.value
