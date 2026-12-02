"""Small statistics helpers with deliberately tricky Python semantics."""


def bucket(value: int, size: int) -> int:
    # floor division: negative values round toward -inf
    return value // size


def mean(values):
    if not values:
        raise ValueError("mean of empty list")
    return sum(values) / len(values)


def rounded(x: float) -> int:
    # banker's rounding
    return round(x)


def histogram(values, size):
    counts = {}
    for v in values:
        b = bucket(v, size)
        counts[b] = counts.get(b, 0) + 1  # insertion order is observable
    return counts
