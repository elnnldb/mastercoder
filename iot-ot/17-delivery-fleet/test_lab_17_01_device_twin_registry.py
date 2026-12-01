from lab_17_01_device_twin_registry import TwinRegistry


def test_registry():
    r = TwinRegistry()
    r.register("d1", "acme")
    r.register("d2", "acme")
    r.register("d3", "other")
    assert r.get("d1") is not None
    assert sorted(r.list_tenant("acme")) == ["d1", "d2"]
