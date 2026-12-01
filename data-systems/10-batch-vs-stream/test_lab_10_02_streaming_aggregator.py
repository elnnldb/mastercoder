from lab_10_02_streaming_aggregator import StreamingAvg


def test_stream_avg():
    s = StreamingAvg()
    assert s.add(2) == 2
    assert s.add(4) == 3
    s.reset()
    assert s.avg == 0
