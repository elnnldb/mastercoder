from lab_12_02_decision_score import DecisionRecord


def test_summary():
    d = DecisionRecord(
        "Cache",
        "local",
        8.5,
        rejected=["redis"],
        risks=["multi-instance skew"],
        revisit_when="multi-region",
    )
    s = d.summary()
    assert "local" in s and "redis" in s
