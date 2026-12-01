from lab_02_02_cycle_detect import has_cycle, topological_hint


def test_cycle():
    assert has_cycle({"a": ["b"], "b": ["c"], "c": ["a"]})
    assert topological_hint({"a": ["b"], "b": ["c"], "c": ["a"]}) is None


def test_dag():
    edges = {"a": ["b"], "b": ["c"], "c": []}
    assert not has_cycle(edges)
    order = topological_hint(edges)
    assert order is not None
    assert order.index("a") < order.index("b") < order.index("c")
