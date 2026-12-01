from lab_00_02_dfd_trust_edges import Zone, sample_edges, crosses_trust_boundary, required_controls

def test_cross_boundary():
    edges = {e.label: e for e in sample_edges()}
    assert crosses_trust_boundary(edges["browser_to_edge"])
    assert not crosses_trust_boundary(edges["svc_to_svc"])

def test_internet_needs_tls():
    e = next(x for x in sample_edges() if x.src == Zone.INTERNET)
    assert "tls" in required_controls(e)
    assert "rate_limit" in required_controls(e)

def test_data_edge_least_privilege():
    e = next(x for x in sample_edges() if x.dst == Zone.DATA)
    assert "least_privilege_db" in required_controls(e)
