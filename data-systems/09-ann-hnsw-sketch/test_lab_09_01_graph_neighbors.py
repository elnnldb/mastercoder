from lab_09_01_graph_neighbors import KnnGraph


def test_graph():
    g = KnnGraph(m=1)
    g.add("a", [0, 0])
    g.add("b", [1, 0])
    g.add("c", [10, 0])
    assert g.neighbors["a"] == ["b"]
    assert g.neighbors["c"] == ["b"]
