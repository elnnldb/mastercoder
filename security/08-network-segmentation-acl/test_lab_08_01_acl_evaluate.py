from lab_08_01_acl_evaluate import Rule, evaluate

def test_default_deny():
    assert evaluate([], "1.2.3.4", 443) == "deny"

def test_first_match():
    rules = [
        Rule("deny", "10.0.0.5/32", 443),
        Rule("allow", "10.0.0.0/24", 443),
    ]
    assert evaluate(rules, "10.0.0.5", 443) == "deny"
    assert evaluate(rules, "10.0.0.8", 443) == "allow"
