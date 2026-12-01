from lab_01_01_security_gates import ChangeSet, gate_pass, missing_gates

def test_all_gates_pass():
    cs = ChangeSet(True, True, True, True)
    assert gate_pass(cs)
    assert missing_gates(cs) == []

def test_missing_secret_scan():
    cs = ChangeSet(True, True, False, True)
    assert not gate_pass(cs)
    assert "secret_scan" in missing_gates(cs)
