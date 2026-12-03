#!/usr/bin/env python3
"""Synthesize the promo's sound design from the timeline's cue list.

    node render.js cues cues.json && python3 sfx.py cues.json audio.wav

Every sound is generated here (filtered noise, sines, envelopes, a shared
convolution reverb); no samples are used. Deterministic: fixed seed.
"""
import json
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


def bp(x, lo, hi, order=2):
    sos = signal.butter(order, [lo, hi], btype="band", fs=SR, output="sos")
    return signal.sosfilt(sos, x)


def lp(x, f, order=2):
    return signal.sosfilt(signal.butter(order, f, btype="low", fs=SR, output="sos"), x)


def hp(x, f, order=2):
    return signal.sosfilt(signal.butter(order, f, btype="high", fs=SR, output="sos"), x)


def norm(x, peak=1.0):
    m = np.max(np.abs(x)) or 1.0
    return x / m * peak


def mono(x, pan=0.0):
    """Equal-power pan to stereo, pan in [-1, 1]."""
    a = (pan + 1) * np.pi / 4
    return np.stack([x * np.cos(a), x * np.sin(a)], axis=1)


# ---------- sound designs ----------

def key(var):
    d = 0.05
    n = rng.standard_normal(int(d * SR))
    click = bp(n, 2200 + 900 * var, 7000) * env_exp(d, 0.004, 0.0004)
    body = np.sin(2 * np.pi * (170 + 40 * var) * t_axis(d)) * env_exp(d, 0.007, 0.001)
    return mono(norm(click * 0.8 + body * 0.35, 0.3), (var - 0.5) * 0.5), 0.05


def tick(var):
    d = 0.12
    t = t_axis(d)
    tone = (np.sin(2 * np.pi * 2350 * t) + 0.35 * np.sin(2 * np.pi * 3520 * t)) * env_exp(d, 0.018, 0.001)
    n = hp(rng.standard_normal(len(t)), 5000) * env_exp(d, 0.002, 0.0003)
    return mono(norm(tone + 0.4 * n, 0.28), (var - 0.5) * 0.6), 0.12


def count(var):
    d = 0.04
    t = t_axis(d)
    x = np.sin(2 * np.pi * (3900 + 300 * var) * t) * env_exp(d, 0.006, 0.0005)
    return mono(norm(x, 0.14), (var - 0.5) * 0.8), 0.04


def dull(var):
    d = 0.08
    t = t_axis(d)
    x = lp(np.sin(2 * np.pi * 620 * t) + 0.3 * rng.standard_normal(len(t)), 1800) * env_exp(d, 0.012, 0.001)
    return mono(norm(x, 0.14), (var - 0.5) * 0.4), 0.1


def soft(var):
    d = 0.18
    t = t_axis(d)
    f = 920 - 260 * (t / d)
    x = np.sin(2 * np.pi * np.cumsum(f) / SR) * env_exp(d, 0.045, 0.004)
    return mono(lp(norm(x, 0.28), 4000)), 0.2


def pop(var):
    d = 0.16
    t = t_axis(d)
    f = 240 + 520 * np.exp(-t / 0.012)
    x = np.sin(2 * np.pi * np.cumsum(f) / SR) * env_exp(d, 0.035, 0.0008)
    n = bp(rng.standard_normal(len(t)), 1500, 6000) * env_exp(d, 0.003, 0.0003)
    return mono(norm(x + 0.25 * n, 0.32), (var - 0.5) * 0.3), 0.25


def error(var):
    d = 0.34
    t = t_axis(d)
    x = sum(signal.sawtooth(2 * np.pi * f * t) for f in (138, 141.5))
    x = lp(x, 900, 4) * env_exp(d, 0.09, 0.006)
    x2 = np.sin(2 * np.pi * 70 * t) * env_exp(d, 0.08, 0.004)
    return mono(norm(x + 0.8 * x2, 0.3)), 0.3


def success(var):
    d = 1.4
    t = t_axis(d)
    out = np.zeros(len(t))
    for delay, f0 in ((0.0, 987.77), (0.075, 1479.98)):
        k = int(delay * SR)
        tt = t[: len(t) - k]
        tone = sum(a * np.sin(2 * np.pi * f0 * m * tt) * np.exp(-tt / (0.38 / m))
                   for m, a in ((1, 1.0), (2, 0.18), (3, 0.06)))
        tone *= np.clip(tt / 0.003, 0, 1)
        out[k:] += tone
    return mono(norm(out, 0.24)), 0.45


def whoosh(var):
    pre, d = 0.32, 0.95
    t = t_axis(d)
    n = rng.standard_normal((len(t), 2))
    shape = np.exp(-((t - pre) / 0.17) ** 2)
    centre = 400 + 2600 * np.exp(-((t - pre) / 0.2) ** 2)
    out = np.zeros_like(n)
    block = 512
    for ch in range(2):
        zi = None
        for s in range(0, len(t), block):
            c = centre[s]
            sos = signal.butter(2, [max(c * 0.45, 60), min(c * 1.9, 20000)], btype="band", fs=SR, output="sos")
            if zi is None:
                zi = signal.sosfilt_zi(sos) * 0
            y, zi = signal.sosfilt(sos, n[s:s + block, ch], zi=zi)
            out[s:s + block, ch] = y
    pan = np.clip((t - pre) / 0.35, -1, 1)
    gl, gr = np.cos((pan + 1) * np.pi / 4), np.sin((pan + 1) * np.pi / 4)
    out[:, 0] *= shape * gl * 1.4
    out[:, 1] *= shape * gr * 1.4
    return norm(out, 0.32), 0.35, pre


def riser(var):
    d = 1.5
    t = t_axis(d)
    prog = t / d
    n = rng.standard_normal(len(t))
    noise = hp(n, 800) * prog ** 2.4
    f = 180 + 900 * prog ** 2
    tone = np.sin(2 * np.pi * np.cumsum(f) / SR) * prog ** 3 * 0.25
    x = (noise * 0.55 + tone) * np.minimum(1, (d - t) / 0.03)
    st = np.stack([x, np.roll(x, 37)], axis=1)
    return norm(st, 0.2), 0.3


def impact(var):
    d = 2.2
    t = t_axis(d)
    f = 46 + 70 * np.exp(-t / 0.05)
    sub = np.sin(2 * np.pi * np.cumsum(f) / SR) * env_exp(d, 0.42, 0.002)
    knock = lp(rng.standard_normal(len(t)), 2500) * env_exp(d, 0.025, 0.0005)
    body = lp(rng.standard_normal(len(t)), 300) * env_exp(d, 0.18, 0.002)
    x = np.tanh(1.6 * (sub + 0.35 * knock + 0.3 * body))
    return mono(norm(x, 0.36)), 0.5


def shimmer(var):
    d = 2.0
    t = t_axis(d)
    out = np.zeros((len(t), 2))
    for i in range(9):
        f = rng.uniform(2400, 6200)
        k = int(rng.uniform(0, 0.55) * SR)
        tt = t[: len(t) - k]
        tone = np.sin(2 * np.pi * f * tt) * np.exp(-tt / 0.25) * np.clip(tt / 0.004, 0, 1)
        out[k:] += mono(tone, rng.uniform(-0.8, 0.8))
    return norm(out, 0.09), 0.8


def outro(var):
    d = 2.2
    t = t_axis(d)
    n = rng.standard_normal(len(t))
    x = lp(n, 1400) * np.sin(np.pi * np.clip(t / d, 0, 1)) ** 2
    sub = np.sin(2 * np.pi * 55 * t) * np.sin(np.pi * np.clip(t / d, 0, 1)) * 0.6
    return mono(norm(x * 0.5 + sub, 0.22)), 0.5


DESIGNS = dict(key=key, tick=tick, count=count, dull=dull, soft=soft, pop=pop, error=error,
               success=success, whoosh=whoosh, riser=riser, impact=impact, shimmer=shimmer, outro=outro)


def reverb_ir(dur=1.6):
    t = t_axis(dur)
    ir = rng.standard_normal((len(t), 2)) * np.exp(-t / 0.42)[:, None]
    ir = np.stack([lp(ir[:, 0], 6000), lp(ir[:, 1], 5600)], axis=1)
    ir[: int(0.012 * SR)] = 0  # pre-delay
    return ir / np.sqrt(np.sum(ir ** 2, axis=0))


def bed(duration):
    t = t_axis(duration)
    x = np.zeros(len(t))
    for f, a in ((55.0, 1.0), (82.41, 0.55), (110.0, 0.4), (164.81, 0.18)):
        lfo = 1 + 0.25 * np.sin(2 * np.pi * (0.05 + f / 4000) * t)
        x += a * lfo * (np.sin(2 * np.pi * f * t) + 0.5 * np.sin(2 * np.pi * f * 1.003 * t + 1.3))
    air = lp(hp(rng.standard_normal(len(t)), 300), 1200) * 0.05
    x = lp(x, 500) + air
    fade = np.minimum(1, t / 2.0) * np.minimum(1, (duration - t) / 2.5)
    st = np.stack([x, np.roll(x, int(0.011 * SR))], axis=1) * fade[:, None]
    return norm(lp(st.T, 320).T, 0.04)


def main(cues_path, out_path):
    meta = json.load(open(cues_path))
    dur = meta["duration"] + 0.2
    n = int(dur * SR)
    dry = np.zeros((n, 2))
    wet_send = np.zeros((n, 2))
    for i, c in enumerate(meta["cues"]):
        if c["gain"] <= 0:
            continue
        var = (i * 0.618034) % 1.0
        res = DESIGNS[c["type"]](var)
        snd, send = res[0], res[1]
        pre = res[2] if len(res) > 2 else 0.0
        start = int((c["t"] - pre) * SR)
        if start < 0:
            snd, start = snd[-start:], 0
        end = min(n, start + len(snd))
        dry[start:end] += snd[: end - start] * c["gain"]
        wet_send[start:end] += snd[: end - start] * c["gain"] * send
    ir = reverb_ir()
    wet = np.stack([signal.fftconvolve(wet_send[:, ch], ir[:, ch])[:n] for ch in range(2)], axis=1)
    mix = dry + 0.32 * wet + bed(dur)
    mix = hp(mix.T, 28).T
    mix = np.tanh(mix * 1.15) / np.tanh(1.15)  # gentle saturation, no hard clipping
    mix = norm(mix, 0.89)
    pcm = (mix * 32767).astype("<i2")
    with wave.open(out_path, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())
    print(f"wrote {out_path}: {dur:.1f}s, {len(meta['cues'])} cues")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2])
