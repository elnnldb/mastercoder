from lab_16_02_partial_outage_degrade import DegradingClient


def test_degrade():
    c: DegradingClient[str] = DegradingClient()
    assert c.call(lambda: (_ for _ in ()).throw(RuntimeError()), lambda: "cached") == "cached"
    assert c.degrades == 1
    assert c.call(lambda: "live", lambda: "cached") == "live"
