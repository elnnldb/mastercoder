"""Lab 15-02 — Self-service catalog

WHY: Tickets don't scale. Self-service entries expose actions + docs + cost.

WORKED EXAMPLE: request env; estimate cost; track fulfillment state.

HARD MODE: blank and rebuild.
"""
from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum


class RequestState(str, Enum):
    OPEN = "open"
    FULFILLED = "fulfilled"
    REJECTED = "rejected"


@dataclass
class CatalogItem:
    id: str
    title: str
    cost_units: int
    docs_url: str


@dataclass
class ServiceRequest:
    item_id: str
    requester: str
    state: RequestState = RequestState.OPEN


@dataclass
class Catalog:
    items: dict[str, CatalogItem] = field(default_factory=dict)
    requests: list[ServiceRequest] = field(default_factory=list)

    def add_item(self, item: CatalogItem) -> None:
        self.items[item.id] = item

    def request(self, item_id: str, requester: str) -> ServiceRequest:
        if item_id not in self.items:
            raise KeyError(item_id)
        req = ServiceRequest(item_id, requester)
        self.requests.append(req)
        return req

    def fulfill(self, req: ServiceRequest) -> None:
        req.state = RequestState.FULFILLED

    def estimate_cost(self, item_id: str, qty: int = 1) -> int:
        return self.items[item_id].cost_units * qty
