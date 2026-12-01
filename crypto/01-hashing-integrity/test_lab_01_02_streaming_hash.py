import hashlib

from lab_01_02_streaming_hash import sha256_stream


def test_stream_matches_oneshot():
    data = b"hello-streaming-hash" * 100
    oneshot = hashlib.sha256(data).digest()
    streamed = sha256_stream([data[i : i + 7] for i in range(0, len(data), 7)])
    assert streamed == oneshot
