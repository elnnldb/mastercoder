from lab_16_01_control_map import evidence_for, controls_covering

def test_map():
    assert "rbac_tests" in evidence_for("access_control")
    assert "access_control" in controls_covering("rbac_tests")
