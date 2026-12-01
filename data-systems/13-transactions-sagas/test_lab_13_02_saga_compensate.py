from lab_13_02_saga_compensate import Saga


def test_saga():
    s = Saga()
    state = {"a": 0, "b": 0}
    s.run_step("reserve", lambda: state.__setitem__("a", 1), lambda: state.__setitem__("a", 0))
    try:
        s.run_step("charge", lambda: (_ for _ in ()).throw(RuntimeError("pay fail")), lambda: None)
    except RuntimeError:
        s.compensate_all()
    assert state["a"] == 0
    assert s.log == ["do:reserve", "undo:reserve"]
