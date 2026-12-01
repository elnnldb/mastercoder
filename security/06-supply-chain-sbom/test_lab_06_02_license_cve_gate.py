from lab_06_02_license_cve_gate import Finding, gate_failures, may_release

def test_ok():
    assert may_release([Finding("requests", "Apache-2.0", None)])

def test_blocks():
    fs = [
        Finding("old", "MIT", "critical"),
        Finding("x", "GPL-3.0", None),
    ]
    fails = gate_failures(fs)
    assert any(x.startswith("cve:") for x in fails)
    assert any(x.startswith("license:") for x in fails)
    assert not may_release(fs)
