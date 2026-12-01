from lab_13_02_entry_points import main

def test_cli():
    assert main(["greet", "Ada"]).message == "Hello, Ada!"
    assert main(["nope"]).exit_code == 2
