import pytest
from lab_09_01_builder_state import QueryBuilder

def test_builder():
    q = QueryBuilder().table("users").select("id", "name").where("id=1").limit(10).build()
    assert q.sql() == "SELECT id, name FROM users WHERE id=1 LIMIT 10"
    with pytest.raises(ValueError):
        QueryBuilder().build()
