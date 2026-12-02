# Fixture: python-cli

Tiny Python CLI used to evaluate the skill. Traps: floor division of negatives,
banker's rounding, float `str()` formatting, dict insertion order in JSON output,
`json.dumps` separators, error path with exit code 1, usage error with exit code 2.

Run: `cd evals/fixtures/python-cli && echo "3 14 15" | python3 -m stats.cli 10`
