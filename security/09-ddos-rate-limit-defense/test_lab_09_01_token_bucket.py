from lab_09_01_token_bucket import TokenBucket

def test_burst_then_deny():
    b = TokenBucket.new(3, 1, 0.0)
    assert b.allow(0.0)
    assert b.allow(0.0)
    assert b.allow(0.0)
    assert not b.allow(0.0)
    assert b.allow(1.0)  # refilled 1
