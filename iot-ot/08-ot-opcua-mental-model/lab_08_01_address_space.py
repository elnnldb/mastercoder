"""Lab 08-01 — Address space sketch

**WHY:** OPC UA exposes an address space of nodes — not just flat registers.

**WORKED EXAMPLE:** add folder/variable nodes; lookup by node id.

**HARD MODE:** Wipe; add references; teach NodeId namespaces.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from typing import Any


@dataclass
class UaNode:
    node_id: str
    browse_name: str
    node_class: str  # Object / Variable
    value: Any = None
    children: list[str] = field(default_factory=list)


class AddressSpace:
    def __init__(self) -> None:
        self.nodes: dict[str, UaNode] = {}

    def add(self, node: UaNode, parent_id: str | None = None) -> None:
        self.nodes[node.node_id] = node
        if parent_id is not None:
            self.nodes[parent_id].children.append(node.node_id)
