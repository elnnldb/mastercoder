from lab_13_02_blameless_actions import ActionItem, filter_blameless


def test_filter():
    items = [
        ActionItem("be more careful next time", "team", "2024-02-01"),
        ActionItem("add deploy freeze gate on error budget", "sre", "2024-02-01"),
        ActionItem("add alert on queue depth", "", "2024-02-01"),
    ]
    ok = filter_blameless(items)
    assert len(ok) == 1
    assert "error budget" in ok[0].description
