from lab_00_02_quality_gates_checklist import should_block, gate_report


def test_advisory_alone_does_not_block():
    assert not should_block({"style_hint"})
    assert gate_report({"style_hint"})["advisory"] == ["style_hint"]


def test_lint_blocks():
    assert should_block({"lint", "style_hint"})
    assert "lint" in gate_report({"lint"})["blocking"]
