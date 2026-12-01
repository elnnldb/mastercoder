import pytest
from lab_08_01_embedding_store import EmbeddingStore


def test_store():
    s = EmbeddingStore(3)
    s.upsert("a", [1, 0, 0])
    s.upsert("b", [0, 1, 0])
    assert len(s) == 2
    assert s.get("a") == [1.0, 0.0, 0.0]
    with pytest.raises(ValueError):
        s.upsert("c", [1, 2])
