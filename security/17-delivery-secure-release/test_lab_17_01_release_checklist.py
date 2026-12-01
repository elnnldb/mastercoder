from lab_17_01_release_checklist import ReleaseCandidate, can_ship, blockers

def test_ship():
    ok = ReleaseCandidate(True, True, True, 0, True)
    assert can_ship(ok)
    bad = ReleaseCandidate(False, True, True, 1, True)
    assert set(blockers(bad)) >= {"sbom", "critical_cves"}
