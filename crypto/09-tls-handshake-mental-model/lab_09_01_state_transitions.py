"""Lab 09-01 — TLS handshake state transitions (sketch)

WHY: You will debug TLS forever. A simplified state machine builds intuition.
This is NOT a TLS implementation.

WORKED EXAMPLE: ClientHello → ServerHello → Finished path.

HARD MODE: blank and rebuild in 48h.
"""
from __future__ import annotations

from enum import Enum, auto


class TlsState(Enum):
    START = auto()
    WAIT_SERVER_HELLO = auto()
    WAIT_FINISHED = auto()
    CONNECTED = auto()
    ERROR = auto()


class Event(Enum):
    SEND_CLIENT_HELLO = auto()
    RECV_SERVER_HELLO = auto()
    RECV_FINISHED = auto()
    FAIL = auto()


TRANSITIONS: dict[tuple[TlsState, Event], TlsState] = {
    (TlsState.START, Event.SEND_CLIENT_HELLO): TlsState.WAIT_SERVER_HELLO,
    (TlsState.WAIT_SERVER_HELLO, Event.RECV_SERVER_HELLO): TlsState.WAIT_FINISHED,
    (TlsState.WAIT_FINISHED, Event.RECV_FINISHED): TlsState.CONNECTED,
}


def step(state: TlsState, event: Event) -> TlsState:
    if event == Event.FAIL:
        return TlsState.ERROR
    return TRANSITIONS.get((state, event), TlsState.ERROR)
