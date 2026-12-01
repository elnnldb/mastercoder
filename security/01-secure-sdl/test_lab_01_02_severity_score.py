from lab_01_02_severity_score import Level, severity, blocks_release

def test_critical():
    assert severity(Level.HIGH, Level.HIGH) == Level.CRITICAL
    assert severity(Level.CRITICAL, Level.MEDIUM) == Level.CRITICAL

def test_medium_and_gate():
    assert severity(Level.MEDIUM, Level.LOW) == Level.MEDIUM
    assert blocks_release(Level.HIGH)
    assert not blocks_release(Level.MEDIUM)
