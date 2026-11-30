"""Lab 09-02 — Middleware / Chain of Responsibility

**WHY:** Cross-cutting auth/logging/metrics wrap handlers without
editing every endpoint.

**WORKED EXAMPLE:** pipeline adds request_id then uppercases body.

**HARD MODE:** Short-circuit on auth failure mid-chain.
"""
from __future__ import annotations
from typing import Callable

Handler = Callable[[dict], dict]
Middleware = Callable[[Handler], Handler]


def apply_middleware(handler: Handler, *middleware: Middleware) -> Handler:
    for mw in reversed(middleware):
        handler = mw(handler)
    return handler


def add_request_id(next_handler: Handler) -> Handler:
    def inner(req: dict) -> dict:
        req = {**req, "request_id": req.get("request_id", "req-1")}
        return next_handler(req)
    return inner


def uppercase_body(next_handler: Handler) -> Handler:
    def inner(req: dict) -> dict:
        body = str(req.get("body", "")).upper()
        return next_handler({**req, "body": body})
    return inner


def echo_handler(req: dict) -> dict:
    return {"ok": True, "echo": req.get("body"), "request_id": req.get("request_id")}
