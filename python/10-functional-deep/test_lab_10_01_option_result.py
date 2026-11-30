from lab_10_01_option_result import parse_int, double_positive, Ok, Err

def test_result_chain():
    assert parse_int("3").and_then(double_positive) == Ok(6)
    assert parse_int("x").and_then(double_positive) == Err("not an int: 'x'")
    assert parse_int("0").and_then(double_positive) == Err("must be positive")
