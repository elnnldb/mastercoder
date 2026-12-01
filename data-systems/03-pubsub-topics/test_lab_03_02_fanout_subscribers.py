from lab_03_02_fanout_subscribers import Fanout


def test_isolation():
    f = Fanout()
    ok = []
    f.subscribe(lambda _: (_ for _ in ()).throw(RuntimeError("boom")))
    f.subscribe(ok.append)
    f.publish("x")
    assert ok == ["x"]
    assert f.errors == 1
