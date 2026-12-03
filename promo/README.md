# Promo video

A 93-second 1920×1080 / 60 fps narrated ad for the skill: a hook, the problem in plain
words, how it works, the evidence, how to install it (Claude Code plugin, or the
install script for Codex, Cursor, Gemini CLI and Copilot), how to use it, and a call to
action. It is built from code, so it can be rebuilt when the numbers or the voice change.

- `voiceover.json`: the script, one entry per line, plus the voice and speed.
- `tts.py`: reads each line with [Kokoro-82M](https://huggingface.co/hexgrad/Kokoro-82M)
  (Apache-2.0, voice `am_michael`), trims silence, and writes `<id>.wav` plus
  `durations.json` with each line's length and word timings.
- `scene.html`: the animation. Its timeline is built from `durations.json`: every scene
  starts when its line starts, and key visuals appear on the spoken word. `render(t)`
  draws the frame at time `t`, so every frame is deterministic. `window.META` gives the
  duration, the motion cues and the speech windows.
- `render.js`: captures frames with Playwright/Chromium and encodes them with ffmpeg.
- `sfx.py`: mixes the soundtrack. The voice sits on top. A quiet drone holds the hook,
  then a low hit drops the music in: a 96 BPM Am–F–C–G pad with a soft pluck arpeggio
  and kick, ducked ~9 dB under the voice. The motion sounds (airy swishes, a swell, low
  hits and soft mallet chords) only play between lines and are gated to silence inside
  every speech window. Everything is synthesized, no samples.
- `loudnorm.sh`: two-pass linear normalization to -16 LUFS, -1.5 dBTP.

```bash
# voice (Python 3.12 venv: pip install kokoro==0.9.4 soundfile, plus spaCy en_core_web_sm)
python tts.py voiceover.json vo/
export VO_JSON=vo/durations.json
node render.js cues meta.json
python3 sfx.py meta.json vo/ audio.wav && ./loudnorm.sh audio.wav audio_n.wav
node render.js video video.mp4 60
ffmpeg -i video.mp4 -i audio_n.wav -map 0:v -map 1:a -c:v copy -c:a aac -b:a 256k \
  -shortest -movflags +faststart port-to-rust-promo.mp4
node render.js stills stills/ 1.3 2.9 8 18.5 27.5 39.5 49.5 57.5 62.5 68.8 76.6 83.8 90   # review frames
```

**Replacing the voice with a human recording:** record each line from `voiceover.json`
as `vo/<id>.wav` (any sample rate, silence trimmed), then write `vo/durations.json`
with each file's length in seconds (`{"durations": {"hook1": 1.1, ...}}`; word timings
are optional, missing ones are estimated). The timeline and the mix follow the new
lengths with no other changes.

Needs Node with Playwright, ffmpeg, Python 3 with numpy and scipy, and the Inter and
JetBrains Mono fonts. The numbers on screen come from `benchmark/tier-b/*/results.json`.
