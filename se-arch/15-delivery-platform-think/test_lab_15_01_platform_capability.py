from lab_15_01_platform_capability import Capability, Maturity, ga_ready, by_owner


def test_caps():
    caps = [
        Capability("ci", "platform", Maturity.GA, "99.9%"),
        Capability("gpu-runners", "platform", Maturity.BETA, "99%"),
        Capability("secrets", "security", Maturity.GA, "99.99%"),
    ]
    assert [c.name for c in ga_ready(caps)] == ["ci", "secrets"]
    assert by_owner(caps, "platform") == ["ci", "gpu-runners"]
