from lab_01_02_adr_record import ADR, AdrStatus, accept, supersede, is_active


def test_accept():
    a = ADR(1, "Use SQLite", AdrStatus.PROPOSED, "proto", "sqlite")
    accept(a)
    assert is_active(a)


def test_supersede_chain():
    old = ADR(1, "SQLite", AdrStatus.ACCEPTED, "c", "sqlite")
    new = ADR(2, "Postgres", AdrStatus.PROPOSED, "scale", "pg", consequences=["ops cost"])
    old, new = supersede(old, new)
    assert old.status == AdrStatus.SUPERSEDED
    assert new.supersedes == 1 and is_active(new)
