"""A ~160 KB JSON document shaped like typical API output (records with
strings, numbers, booleans, nested arrays). Deterministic."""
import json, random, sys
r = random.Random(7)
recs = [{"id": i, "name": f"user{i}", "email": f"user{i}@example.com",
         "active": r.random() < 0.5, "score": round(r.uniform(0, 100), 3),
         "tags": [r.choice(["a", "bb", "ccc", "été"]) for _ in range(r.randint(0, 5))],
         "address": {"city": r.choice(["Baku", "Ganja", "Berlin"]), "zip": f"{r.randint(1000, 99999)}",
                     "geo": [r.uniform(-90, 90), r.uniform(-180, 180)]},
         "note": None if r.random() < 0.3 else "line\\n with \\\"escapes\\\" \\u00e9"}
        for i in range(500)]
sys.stdout.write(json.dumps(recs, indent=1))
