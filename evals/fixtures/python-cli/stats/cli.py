import json
import sys

from stats.core import histogram, mean, rounded


def main(argv):
    if len(argv) < 2:
        print("usage: stats <bucket-size>", file=sys.stderr)
        return 2
    size = int(argv[1])
    values = [int(tok) for tok in sys.stdin.read().split()]
    try:
        m = mean(values)
    except ValueError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1
    print(f"mean={m}")
    print(f"rounded={rounded(m)}")
    print(json.dumps({str(k): v for k, v in histogram(values, size).items()}))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
