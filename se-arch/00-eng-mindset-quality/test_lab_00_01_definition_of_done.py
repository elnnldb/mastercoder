from lab_00_01_definition_of_done import is_done, missing, DEFAULT_DOD


def test_incomplete_not_done():
    assert not is_done({"unit_tests_green"})
    assert "peer_review" in missing({"unit_tests_green"})


def test_all_required_done():
    sat = {c.name for c in DEFAULT_DOD if c.required}
    assert is_done(sat)
    assert missing(sat) == []
