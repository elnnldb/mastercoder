import pytest
from lab_02_01_parameterized_query import select_by_column, reject_raw_interpolation, QueryDefenseError

def test_bound_params():
    q = select_by_column("users", "id", "42")
    assert q.sql == "SELECT * FROM users WHERE id = ?"
    assert q.params == ("42",)

def test_reject_bad_table():
    with pytest.raises(QueryDefenseError):
        select_by_column("users; DROP TABLE users--", "id", 1)

def test_reject_interpolation():
    with pytest.raises(QueryDefenseError):
        reject_raw_interpolation("SELECT * FROM users WHERE id = '1'")
