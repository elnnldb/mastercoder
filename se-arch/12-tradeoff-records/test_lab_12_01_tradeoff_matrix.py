from lab_12_01_tradeoff_matrix import OptionScore, rank, weighted_total


def test_rank():
    weights = {"latency": 0.5, "cost": 0.3, "complexity": 0.2}
    opts = [
        OptionScore("redis", {"latency": 9, "cost": 5, "complexity": 6}),
        OptionScore("local", {"latency": 10, "cost": 9, "complexity": 8}),
    ]
    assert rank(opts, weights)[0] == "local"
    assert weighted_total(opts[1], weights) > weighted_total(opts[0], weights)
