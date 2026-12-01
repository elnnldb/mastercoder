from lab_01_01_requirement_parse import parse_requirement, must_requirements, Priority


def test_shall_is_must():
    r = parse_requirement("The system SHALL reject unsigned payloads.")
    assert r.priority == Priority.MUST


def test_filter_must():
    lines = [
        "Service MUST log request ids.",
        "UI SHOULD animate transitions.",
        "Docs MAY include diagrams.",
    ]
    musts = must_requirements(lines)
    assert len(musts) == 1
    assert "log request" in musts[0].text
