from stats.core import bucket, rounded


def test_bucket_negative():
    assert bucket(-7, 2) == -4


def test_rounded_half_even():
    assert rounded(2.5) == 2
