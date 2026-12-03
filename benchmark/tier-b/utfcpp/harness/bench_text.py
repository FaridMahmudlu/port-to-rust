"""~1 MB of mixed-script text (ASCII, Latin, Cyrillic, CJK, emoji) with 1% of
bytes damaged. Deterministic."""
import random
import sys
r = random.Random(11)
words = ["hello", "world", "Bakı", "şəhər", "привет", "мир", "日本語", "テキスト", "😀", "🚀", "naïve", "Ελληνικά"]
text = bytearray(" ".join(r.choice(words) for _ in range(120000)).encode())
for _ in range(len(text) // 100):
    text[r.randrange(len(text))] = r.randrange(256)
sys.stdout.buffer.write(bytes(text))
