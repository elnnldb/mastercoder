from lab_09_01_state_transitions import Event, TlsState, step


def test_happy_path():
    s = TlsState.START
    s = step(s, Event.SEND_CLIENT_HELLO)
    s = step(s, Event.RECV_SERVER_HELLO)
    s = step(s, Event.RECV_FINISHED)
    assert s == TlsState.CONNECTED


def test_bad_event_errors():
    assert step(TlsState.START, Event.RECV_FINISHED) == TlsState.ERROR
