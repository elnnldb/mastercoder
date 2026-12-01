from lab_00_02_safety_priority import worse, Priority, INCIDENT_PRIORITY


def test_safety_wins():
    assert worse("estop_fault", "telemetry_gap") == "estop_fault"
    assert INCIDENT_PRIORITY["estop_fault"] is Priority.SAFETY
