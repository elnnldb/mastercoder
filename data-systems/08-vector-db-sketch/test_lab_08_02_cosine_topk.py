from lab_08_01_embedding_store import EmbeddingStore
from lab_08_02_cosine_topk import cosine, top_k


def test_cosine_topk():
    s = EmbeddingStore(2)
    s.upsert("x", [1, 0])
    s.upsert("y", [0, 1])
    s.upsert("z", [0.9, 0.1])
    assert cosine([1, 0], [1, 0]) == 1.0
    hits = top_k(s, [1, 0], 2)
    assert hits[0][0] == "x"
    assert hits[1][0] == "z"
