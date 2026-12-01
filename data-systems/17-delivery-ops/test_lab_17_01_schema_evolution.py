from lab_17_01_schema_evolution import Field, Schema, compatible


def test_schema():
    v1 = Schema((Field("id", True), Field("name", True)))
    v2 = Schema((Field("id", True), Field("name", True), Field("email", False)))
    v_bad = Schema((Field("id", True),))
    assert compatible(v1, v2)
    assert not compatible(v1, v_bad)
