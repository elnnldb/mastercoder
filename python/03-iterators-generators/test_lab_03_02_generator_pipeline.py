from lab_03_02_generator_pipeline import pipeline, averager

def test_pipeline():
    assert pipeline(range(6)) == [0, 4, 16]

def test_averager():
    gen = averager()
    next(gen)
    assert gen.send(10) == 10
    assert gen.send(20) == 15
