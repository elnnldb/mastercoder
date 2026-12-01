from lab_09_01_graph_neighbors import KnnGraph
from lab_09_02_hnsw_search_sketch import greedy_search


def test_greedy():
    g = KnnGraph(m=2)
    g.add("a", [0.0])
    g.add("b", [1.0])
    g.add("c", [2.0])
    assert greedy_search(g, [0.1], "c") == "a"
