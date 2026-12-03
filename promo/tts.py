#!/usr/bin/env python3
"""Synthesize the narration with Kokoro-82M (Apache-2.0), one WAV per line.

    python tts.py voiceover.json outdir/      (needs: pip install kokoro soundfile)

Writes outdir/<id>.wav (24 kHz) and outdir/durations.json (line lengths and word times). Replace any line's WAV with
a human recording of the same text to swap in a real voice; the timeline adapts.
"""
import json
import os
import sys

import numpy as np
import soundfile as sf
from kokoro import KPipeline

spec = json.load(open(sys.argv[1]))
out = sys.argv[2]
os.makedirs(out, exist_ok=True)
pipe = KPipeline(lang_code="a")
durations, words = {}, {}
for line in spec["lines"]:
    chunks, wl, offset = [], [], 0.0
    for res in pipe(line["text"], voice=spec["voice"], speed=spec["speed"]):
        a = res.audio.numpy()
        for tk in res.tokens or []:
            if tk.start_ts is not None and tk.text.strip():
                wl.append([tk.text, round(offset + tk.start_ts, 3), round(offset + (tk.end_ts or tk.start_ts), 3)])
        chunks.append(a)
        offset += len(a) / 24000
    audio = np.concatenate(chunks)
    # trim leading/trailing silence to 20 ms so the timeline controls the gaps
    idx = np.where(np.abs(audio) > 0.01)[0]
    lead = max(0, idx[0] - 480)
    audio = audio[lead: idx[-1] + 480]
    words[line["id"]] = [[w, round(a - lead / 24000, 3), round(b - lead / 24000, 3)] for w, a, b in wl]
    sf.write(os.path.join(out, line["id"] + ".wav"), audio, 24000)
    durations[line["id"]] = round(len(audio) / 24000, 3)
    print(f"{line['id']:8s} {durations[line['id']]:6.2f}s")
json.dump({"durations": durations, "words": words}, open(os.path.join(out, "durations.json"), "w"), indent=1)
print(f"total speech {sum(durations.values()):.1f}s")
