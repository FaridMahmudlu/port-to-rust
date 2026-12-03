# Promo video

A 59-second 1920×1080 / 60 fps promo, built from code so it can be rebuilt when the
numbers change.

- `scene.html`: the whole animation. `render(t)` draws the frame at time `t` (seconds),
  so every frame is deterministic. The timeline also emits sound cues (`window.META`).
- `render.js`: captures frames with Playwright/Chromium and encodes them with ffmpeg.
- `sfx.py`: synthesizes the sound design from the cues (key clicks, UI ticks, whooshes,
  riser, impact, confirmation tones, a low pad, shared reverb). No samples.
- `loudnorm.sh`: two-pass linear normalization to -16 LUFS, -1.5 dBTP.

```bash
node render.js cues cues.json
python3 sfx.py cues.json audio.wav && ./loudnorm.sh audio.wav audio_n.wav
node render.js video video.mp4 60
ffmpeg -i video.mp4 -i audio_n.wav -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k \
  -shortest -movflags +faststart port-to-rust-promo.mp4
node render.js stills stills/ 6 10.5 16.5 30.5 37 46.5 52 57   # review frames
```

Needs Node with Playwright, ffmpeg, Python 3 with numpy and scipy, and the Inter and
JetBrains Mono fonts. The numbers on screen come from `benchmark/tier-b/*/results.json`.
