from lab_11_01_strangler_route import route, percent_rollout


def test_path_route():
    assert route("/v2/orders") == "new"
    assert route("/orders") == "old"


def test_percent_deterministic():
    a = percent_rollout("user-1", 100)
    b = percent_rollout("user-1", 0)
    assert a == "new" and b == "old"
    assert percent_rollout("user-1", 50) == percent_rollout("user-1", 50)
