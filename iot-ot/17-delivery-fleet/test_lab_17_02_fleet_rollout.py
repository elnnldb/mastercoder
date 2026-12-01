from lab_17_02_fleet_rollout import FleetRollout


def test_rollout():
    ids = [f"d{i}" for i in range(10)]
    r = FleetRollout(ids)
    w1 = r.next_wave(0.2)
    assert len(w1) == 2
    w2 = r.next_wave(0.2)
    assert len(w2) == 2
    assert set(w1).isdisjoint(w2)
