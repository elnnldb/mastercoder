from lab_01_01_abc_protocols import JsonLikeSerializer, StringSource, slurp, Readable

def test_serializer_roundtrip():
    s = JsonLikeSerializer()
    assert s.loads(s.dumps(42)) == 42
    assert s.loads(s.dumps("hi")) == "hi"

def test_readable_protocol():
    assert isinstance(StringSource("  x  "), Readable)
    assert slurp(StringSource("  x  ")) == "x"
