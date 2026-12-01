from lab_13_01_timeline_parse import parse_line, duration_seconds


def test_timeline():
    lines = [
        "2024-01-01T10:00:00Z|detect|p99 spike",
        "2024-01-01T10:05:00Z|mitigate|rollback",
        "2024-01-01T10:20:00Z|resolve|stable",
    ]
    ev = [parse_line(l) for l in lines]
    assert duration_seconds(ev, "detect", "mitigate") == 300
    assert duration_seconds(ev, "detect", "resolve") == 1200
