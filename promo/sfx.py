#!/usr/bin/env python3
"""Mix the promo's soundtrack: voice-over, a soft music bed and motion sounds.

    VO_JSON=vo/durations.json node render.js cues meta.json
    python3 sfx.py meta.json vo/ audio.wav

meta.json comes from the timeline (window.META): duration, motion cues and
the speech windows. vo/ holds one <id>.wav per voice-over line (tts.py).

Rules the mix follows:
  * motion sounds never play over speech: they are hard-gated (with short
    fades) to silence inside every speech window;
  * the music bed ducks about 9 dB under the voice and comes back up in the
    gaps;
  * everything is synthesized (no samples) and deterministic (fixed seed).
"""
import json
import os
import sys
import wave

import numpy as np
from scipy import signal

SR = 48_000
rng = np.random.default_rng(7)


def t_axis(dur):
    return np.arange(int(dur * SR)) / SR


def env_exp(dur, decay, attack=0.002):
    t = t_axis(dur)
    a = np.clip(t / attack, 0, 1) if attack > 0 else 1.0
    return a * np.exp(-t / decay)


def lp(x, f, order=2):
    return signal.sosfilt(signal.butter(order, f, btype="low", fs=SR, output="sos"), x, axis=0)


def hp(x, f, order=2):
    return signal.sosfilt(signal.butter(order, f, btype="high", fs=SR, output="sos"), x, axis=0)


def norm(x, peak=1.0):
    m = np.max(np.abs(x)) or 1.0
    return x / m * peak


def mono(x, pan=0.0):
    a = (pan + 1) * np.pi / 4
    return np.stack([x * np.cos(a), x * np.sin(a)], axis=1)


def smooth(x, attack, release):
    """One-pole envelope follower with separate attack/release times."""
    a, r = np.exp(-1 / (attack * SR)), np.exp(-1 / (release * SR))
    y = np.empty_like(x)
    s = 0.0
    for i, v in enumerate(x):
        c = a if v > s else r
        s = c * s + (1 - c) * v
        y[i] = s
    return y


# ---------- harmony: the bed and the chimes share one progression ----------

BPM = 96
BEAT = 60 / BPM
CHORD_LEN = 8 * BEAT  # two bars per chord
CHORDS = [  # Am - F - C - G, warm low voicings
    (110.00, 164.81, 220.00, 261.63, 329.63),
    (87.31, 130.81, 220.00, 261.63, 349.23),
    (130.81, 196.00, 261.63, 329.63, 392.00),
    (98.00, 146.83, 196.00, 246.94, 293.66),
]
START = 0.0  # music start (set from META); the chord grid is anchored here


def chord_at(t, final_from):
    if t >= final_from:
        return CHORDS[0]
    return CHORDS[int(max(0.0, t - START) // CHORD_LEN) % len(CHORDS)]


def regions(start, final_from, duration):
    b = list(np.arange(start, final_from, CHORD_LEN)) + [final_from, duration]
    b = sorted(set(round(x, 4) for x in b if start <= x <= duration))
    return list(zip(b[:-1], b[1:]))


def bed(duration, final_from):
    """Warm detuned pad following the progression from START to the end."""
    t = t_axis(duration)
    out = np.zeros((len(t), 2))
    xf = 0.8
    for a, b in regions(START, final_from, duration):
        notes = chord_at(a + 1e-3, final_from)
        w = np.clip((t - (a - xf / 2)) / xf, 0, 1) * np.clip(((b + xf / 2) - t) / xf, 0, 1)
        w = np.sin(w * np.pi / 2) ** 2
        lo, hi = max(0, int((a - xf) * SR)), min(len(t), int((b + xf) * SR))
        tt = t[lo:hi]
        for j, f in enumerate(notes):
            amp = 1.0 / (1 + 0.35 * j)
            for k, det in enumerate((-0.0025, 0.0025)):
                ph = 2 * np.pi * f * (1 + det) * tt + j + k * 1.7
                tone = np.sin(ph) + 0.22 * np.sin(2 * ph) + 0.06 * np.sin(3 * ph)
                swell = 1 + 0.18 * np.sin(2 * np.pi * (0.11 + 0.03 * j) * tt + j)
                out[lo:hi, k] += amp * tone * swell * w[lo:hi]
    out = lp(out, 1500, 4)
    gate = np.clip((t - START + 0.02) / 0.06, 0, 1) * np.minimum(1, (duration - t) / 3.0)
    return norm(out * gate[:, None], 1.0)


def drone(duration):
    """Low, quiet tension under the hook, before the music drops in."""
    t = t_axis(duration)
    x = np.sin(2 * np.pi * 55 * t) + 0.5 * np.sin(2 * np.pi * 82.41 * t + 1) + 0.25 * np.sin(2 * np.pi * 110.3 * t)
    x = x * (1 + 0.3 * np.sin(2 * np.pi * 0.7 * t))
    air = lp(hp(rng.standard_normal(len(t)), 300), 1500) * 0.25
    env = np.clip(t / 0.4, 0, 1) * (t < START) + (t >= START) * np.exp(-np.maximum(0, t - START) / 0.25)
    return mono(norm((lp(x, 400) + air) * env, 1.0))


def pulse(duration, final_from):
    """Soft rhythmic layer: an eighth-note pluck arpeggio and a gentle low kick."""
    t = t_axis(duration)
    out = np.zeros((len(t), 2))
    step = BEAT / 2
    pat = [0, 2, 3, 4, 3, 2, 1, 2]
    n_steps = int((final_from - START) / step)
    pd = int(0.5 * SR)
    pt = np.arange(pd) / SR
    kd = int(0.4 * SR)
    kt = np.arange(kd) / SR
    kick = np.sin(2 * np.pi * np.cumsum(45 + 55 * np.exp(-kt / 0.03)) / SR) * np.exp(-kt / 0.16)
    kick *= np.clip(kt / 0.004, 0, 1)
    for i in range(n_steps):
        at = START + i * step
        notes = chord_at(at + 1e-3, final_from)
        f = notes[pat[i % 8]] * 2
        a = int(at * SR)
        if a + pd > len(t):
            break
        x = (np.sin(2 * np.pi * f * pt) + 0.3 * np.sin(4 * np.pi * f * pt)) * np.exp(-pt / 0.16) * np.clip(pt / 0.003, 0, 1)
        acc = 1.0 if i % 2 == 0 else 0.7
        out[a:a + pd] += mono(x * acc * 0.5, 0.35 * np.sin(i * 0.9))
        if i % 4 == 0:
            out[a:a + kd] += mono(kick * 0.9)
    out = lp(out, 2600)
    # build in over the first two bars, out over the last bar
    env = np.clip((t - START) / (4 * BEAT), 0.35, 1) * np.clip((final_from - t) / (2 * BEAT), 0, 1)
    return norm(out * env[:, None], 1.0)


# ---------- motion sounds (soft and airy; one low hit for the big moments) ----------

def hit(var, notes):
    """Low cinematic thump: pitched-down sub with a short filtered body."""
    d = 1.6
    t = t_axis(d)
    sub = np.sin(2 * np.pi * np.cumsum(38 + 70 * np.exp(-t / 0.06)) / SR) * env_exp(d, 0.45, 0.003)
    body = lp(rng.standard_normal(len(t)), 500) * env_exp(d, 0.09, 0.002)
    x = np.tanh(1.4 * (sub + 0.4 * body))
    return mono(norm(x, 0.2)), 0.45, 0.0


def swish(var, notes):
    """Airy lowpassed whoosh that sweeps gently left to right."""
    pre, d = 0.28, 0.75
    t = t_axis(d)
    n = rng.standard_normal((len(t), 2))
    shape = np.exp(-((t - pre) / 0.16) ** 2)
    centre = 500 + 1500 * np.exp(-((t - pre) / 0.18) ** 2)
    out = np.zeros_like(n)
    block = 256
    for ch in range(2):
        zi = None
        for s in range(0, len(t), block):
            sos = signal.butter(2, centre[s], btype="low", fs=SR, output="sos")
            if zi is None:
                zi = np.zeros((sos.shape[0], 2))
            y, zi = signal.sosfilt(sos, n[s:s + block, ch], zi=zi)
            out[s:s + block, ch] = y
    pan = np.clip((t - pre) / 0.4, -0.6, 0.6)
    out[:, 0] *= shape * np.cos((pan + 1) * np.pi / 4)
    out[:, 1] *= shape * np.sin((pan + 1) * np.pi / 4)
    return norm(hp(out, 150), 0.16), 0.25, pre


def swell(var, notes):
    """Soft pad that rises into the title reveal and fades out."""
    pre, d = 0.4, 1.4
    t = t_axis(d)
    shape = np.where(t < pre, (t / pre) ** 2, np.exp(-(t - pre) / 0.3))
    x = sum(np.sin(2 * np.pi * f * 2 * t + i) / (1 + i) for i, f in enumerate(notes[1:4]))
    air = lp(hp(rng.standard_normal(len(t)), 1200), 5000) * 0.25
    return mono(norm((x + air) * shape, 0.14)), 0.5, pre


def bloom(var, notes):
    """Soft mallet chord (the bed's current chord, two octaves up)."""
    d = 3.0
    t = t_axis(d)
    out = np.zeros((len(t), 2))
    for i, f0 in enumerate(notes[1:5]):
        f = f0 * 4 if f0 < 200 else f0 * 2
        k = int(i * 0.045 * SR)
        tt = t[: len(t) - k]
        tone = sum(a * np.sin(2 * np.pi * f * m * tt) * np.exp(-tt / (0.9 / m))
                   for m, a in ((1, 1.0), (2, 0.12), (4, 0.03)))
        tone *= np.clip(tt / 0.006, 0, 1)
        out[k:] += mono(tone, (i - 1.5) * 0.35)
    return norm(lp(out, 6000), 0.17), 0.7, 0.0


DESIGNS = dict(swish=swish, swell=swell, bloom=bloom, hit=hit)


def reverb_ir(dur=2.2, decay=0.6):
    t = t_axis(dur)
    ir = rng.standard_normal((len(t), 2)) * np.exp(-t / decay)[:, None]
    ir = np.stack([lp(ir[:, 0], 5000), lp(ir[:, 1], 4600)], axis=1)
    ir[: int(0.02 * SR)] = 0
    return ir / np.sqrt(np.sum(ir ** 2, axis=0))


def read_wav(path):
    with wave.open(path) as w:
        sr, ch, sw = w.getframerate(), w.getnchannels(), w.getsampwidth()
        raw = w.readframes(w.getnframes())
    x = np.frombuffer(raw, "<i2" if sw == 2 else "<f4").astype(np.float64)
    if sw == 2:
        x /= 32768
    x = x.reshape(-1, ch).mean(axis=1)
    if sr != SR:
        g = np.gcd(sr, SR)
        x = signal.resample_poly(x, SR // g, sr // g)
    return x


def main(meta_path, vo_dir, out_path):
    meta = json.load(open(meta_path))
    dur = meta["duration"] + 0.2
    n = int(dur * SR)
    speech = meta["speech"]
    global START
    START = meta.get("music", 0.0)
    final_from = speech[-1]["start"] - 0.6  # the last line rests on the home chord

    # voice-over: high-passed, centred, a touch of room
    vo = np.zeros(n)
    in_speech = np.zeros(n)
    for s in speech:
        x = hp(read_wav(os.path.join(vo_dir, s["id"] + ".wav")), 75)
        a = int(s["start"] * SR)
        b = min(n, a + len(x))
        vo[a:b] += x[: b - a]
        in_speech[a:int(s["end"] * SR)] = 1.0
    vo = norm(vo, 0.6)

    # motion sounds, then gated out of every speech window
    sfx = np.zeros((n, 2))
    send = np.zeros((n, 2))
    for i, c in enumerate(meta["cues"]):
        if c["gain"] <= 0:
            continue
        snd, rv, pre = DESIGNS[c["type"]]((i * 0.618) % 1, chord_at(c["t"], final_from))
        a = int((c["t"] - pre) * SR)
        if a < 0:
            snd, a = snd[-a:], 0
        b = min(n, a + len(snd))
        sfx[a:b] += snd[: b - a] * c["gain"]
        send[a:b] += snd[: b - a] * c["gain"] * rv
    ir = reverb_ir()
    sfx = sfx + 0.35 * np.stack([signal.fftconvolve(send[:, k], ir[:, k])[:n] for k in range(2)], axis=1)
    gate = 1 - np.clip(smooth(in_speech, 0.03, 0.06) * 1.6, 0, 1)
    # also keep it shut from 60 ms before each line starts
    pre = np.zeros(n)
    for s in speech:
        pre[max(0, int((s["start"] - 0.06) * SR)):int(s["end"] * SR)] = 1
    gate = np.minimum(gate, 1 - smooth(pre, 0.02, 0.08))
    sfx *= gate[:, None]

    # music bed, ducked under the voice
    duck_env = smooth(np.maximum(in_speech, pre), 0.25, 0.7)
    duck = 10 ** (-9 * duck_env / 20)
    music = (bed(dur, final_from) + 0.55 * pulse(dur, final_from)) * duck[:, None] + 0.5 * drone(dur)

    room = np.stack([signal.fftconvolve(vo, reverb_ir(0.8, 0.18)[:, k])[:n] for k in range(2)], axis=1)
    mix = mono(vo) * np.sqrt(2) * 0.72 + 0.035 * room + 0.075 * music + 0.55 * sfx
    mix = hp(mix, 30)
    mix = np.tanh(mix * 1.05) / np.tanh(1.05)
    mix = norm(mix, 0.89)
    pcm = (mix * 32767).astype("<i2")
    with wave.open(out_path, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())
    print(f"wrote {out_path}: {dur:.1f}s, {len(speech)} lines, {len(meta['cues'])} cues")


if __name__ == "__main__":
    main(*sys.argv[1:4])
