from lab_14_02_transcript_hash import bind_mac, transcript_hash


def test_length_prefix_prevents_splice_ambiguity():
    # Without length prefixes, b"ab"+b"c" vs b"a"+b"bc" can collide; with prefixes they differ.
    assert transcript_hash([b"ab", b"c"]) != transcript_hash([b"a", b"bc"])
    k = b"k" * 16
    assert bind_mac(k, [b"a", b"b"]) != bind_mac(k, [b"ab"])
