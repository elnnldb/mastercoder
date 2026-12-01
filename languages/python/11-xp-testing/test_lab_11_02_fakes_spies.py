from lab_11_02_fakes_spies import SpyNotifier, UserService

def test_spy():
    spy = SpyNotifier()
    UserService(spy).welcome("u1", "Ada")
    assert spy.calls == [("u1", "Welcome Ada")]
