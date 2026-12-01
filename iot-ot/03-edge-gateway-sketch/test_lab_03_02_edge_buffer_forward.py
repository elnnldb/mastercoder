from lab_03_02_edge_buffer_forward import EdgeBuffer


def test_buffer():
    e = EdgeBuffer(2)
    e.online = False
    e.ingest({"n": 1})
    e.ingest({"n": 2})
    e.ingest({"n": 3})
    e.go_online()
    assert e.forwarded == [{"n": 2}, {"n": 3}]
