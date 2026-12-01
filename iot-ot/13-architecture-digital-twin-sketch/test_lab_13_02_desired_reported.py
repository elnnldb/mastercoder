from lab_13_02_desired_reported import Shadow


def test_shadow():
    s = Shadow()
    s.set_desired(rpm=1000)
    s.set_reported(rpm=800)
    assert s.pending() == {"rpm": 1000}
    s.set_reported(rpm=1000)
    assert s.pending() == {}
