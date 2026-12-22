#!/usr/bin/env python3
"""Synthèse procédurale des musiques chiptune/cracktro et des effets sonores de VOID LANCE.

Tout est original et généré par code (numpy/scipy), sans sample externe.
Sorties : assets/audio/*.wav (SFX) et assets/audio/*.ogg (musiques).
"""
import os
import subprocess
import wave
import numpy as np
from scipy.signal import butter, lfilter

SR = 44100
ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "assets", "audio")
TMP = os.path.join(ROOT, "target", "audio_tmp")
os.makedirs(OUT, exist_ok=True)
os.makedirs(TMP, exist_ok=True)
RNG = np.random.default_rng(20261222)


# ---------------------------------------------------------------------------
# Utilitaires
# ---------------------------------------------------------------------------
def mix(*arrs):
    n = max(len(a) for a in arrs)
    out = np.zeros(n)
    for a in arrs:
        out[: len(a)] += a
    return out


def write_wav(path, data, stereo=False):
    data = np.asarray(data, dtype=np.float64)
    peak = np.max(np.abs(data)) if data.size else 1.0
    if peak > 0.98:
        data = data * (0.98 / peak)
    pcm = (np.clip(data, -1, 1) * 32767.0).astype(np.int16)
    with wave.open(path, "wb") as w:
        w.setnchannels(2 if stereo else 1)
        w.setsampwidth(2)
        w.setframerate(SR)
        if stereo:
            inter = np.empty(pcm.shape[1] * 2, dtype=np.int16)
            inter[0::2] = pcm[0]
            inter[1::2] = pcm[1]
            w.writeframes(inter.tobytes())
        else:
            w.writeframes(pcm.tobytes())


def write_ogg(name, stereo_lr):
    wav = os.path.join(TMP, name.replace(".ogg", ".wav"))
    ogg = os.path.join(OUT, name)
    write_wav(wav, stereo_lr, stereo=True)
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-i", wav, "-c:a", "libvorbis", "-q:a", "5", ogg],
        check=True,
    )
    size = os.path.getsize(ogg)
    print(f"[audio] {name} ({size / 1024:.0f} Ko)")


def midi_freq(m):
    return 440.0 * (2.0 ** ((m - 69.0) / 12.0))


def lowpass(x, cutoff, order=2):
    cutoff = min(cutoff, SR * 0.45)
    b, a = butter(order, cutoff / (SR * 0.5), btype="low")
    return lfilter(b, a, x, axis=-1)


def highpass(x, cutoff, order=2):
    b, a = butter(order, cutoff / (SR * 0.5), btype="high")
    return lfilter(b, a, x, axis=-1)


def bandpass(x, lo, hi, order=2):
    b, a = butter(order, [lo / (SR * 0.5), min(hi, SR * 0.45) / (SR * 0.5)], btype="band")
    return lfilter(b, a, x, axis=-1)


def envelope(n, attack=0.004, decay=0.06, sustain=0.72, release=0.03):
    t = np.arange(n) / SR
    e = np.ones(n)
    a = max(1, int(attack * SR))
    e[:a] = np.linspace(0.0, 1.0, a, endpoint=False)
    e *= sustain + (1.0 - sustain) * np.exp(-np.maximum(0.0, t - attack) / max(decay, 1e-4))
    r = min(n, max(1, int(release * SR)))
    e[-r:] *= np.linspace(1.0, 0.0, r)
    return e


def osc(wave_type, freq, n, duty=0.5, phase=0.0):
    f = np.broadcast_to(np.asarray(freq, dtype=np.float64), (n,))
    ph = phase + np.cumsum(f) / SR
    frac = ph % 1.0
    if wave_type == "sine":
        return np.sin(2 * np.pi * ph)
    if wave_type == "tri":
        return 2.0 * np.abs(2.0 * frac - 1.0) - 1.0
    if wave_type == "saw":
        return 2.0 * frac - 1.0
    if wave_type == "pulse":
        return np.where(frac < duty, 1.0, -1.0)
    if wave_type == "pulse2":
        # pulse plus douce (mélange 50/25%)
        return 0.65 * np.where(frac < duty, 1.0, -1.0) + 0.35 * np.sin(2 * np.pi * ph)
    raise ValueError(wave_type)


def synth_note(
    midi,
    dur,
    wave_type="pulse",
    duty=0.5,
    gain=1.0,
    vib=0.0,
    vib_rate=5.5,
    attack=0.004,
    decay=0.07,
    sustain=0.72,
    release=0.03,
    slide_to=None,
    detune=0.0,
):
    n = int(max(0.02, dur + release) * SR)
    t = np.arange(n) / SR
    f = midi_freq(midi + detune)
    if slide_to is not None:
        f = f * (2.0 ** ((slide_to - midi) * np.minimum(1.0, t / max(dur, 1e-4)) / 12.0))
    if vib > 0:
        f = f * (1.0 + vib * np.sin(2 * np.pi * vib_rate * t) * np.minimum(1.0, t / 0.12))
    x = osc(wave_type, f, n, duty=duty)
    return x * envelope(n, attack, decay, sustain, release) * gain


def add_to(L, R, start, mono, gain=1.0, pan=0.0, wrap=True):
    n = len(L)
    start = int(round(start * SR))
    if mono.ndim == 2:
        left = mono[0]
        right = mono[1]
    else:
        ang = (pan + 1.0) * np.pi * 0.25
        left = mono * (np.cos(ang) * gain)
        right = mono * (np.sin(ang) * gain)
        gain = 1.0
        if mono is not None and gain == 1.0:
            pass
    if mono.ndim == 2:
        left = left * gain
        right = right * gain
    if not wrap:
        e = min(n, start + len(left))
        if e > start:
            L[start:e] += left[: e - start]
            R[start:e] += right[: e - start]
        return
    start = start % n
    m = len(left)
    if m <= n:
        idx = (start + np.arange(m)) % n
        np.add.at(L, idx, left)
        np.add.at(R, idx, right)
    else:
        for s in range(0, m, n):
            chunk_l = left[s : s + n]
            chunk_r = right[s : s + n]
            idx = (start + np.arange(len(chunk_l))) % n
            np.add.at(L, idx, chunk_l)
            np.add.at(R, idx, chunk_r)


def add_echo(L, R, start, mono, gain=1.0, pan=0.0, delay=0.28, feedback=0.33, echoes=3, wrap=True):
    add_to(L, R, start, mono, gain, pan, wrap)
    p = pan
    g = gain * feedback
    for k in range(1, echoes + 1):
        if k % 2 == 1:
            p = -pan if abs(pan) > 0.15 else -0.45
        else:
            p = pan if abs(pan) > 0.15 else 0.45
        add_to(L, R, start + delay * k, mono, g, p, wrap)
        g *= feedback


# ---------------------------------------------------------------------------
# Batterie
# ---------------------------------------------------------------------------
def kick(vel=1.0, length=0.28):
    n = int(length * SR)
    t = np.arange(n) / SR
    f = 46.0 + 115.0 * np.exp(-t * 34.0)
    ph = np.cumsum(f) / SR
    body = np.sin(2 * np.pi * ph) * np.exp(-t * 10.5)
    click = (RNG.standard_normal(n) * np.exp(-t * 180.0)) * 0.25
    click = lowpass(click, 2200)
    return (body + click) * envelope(n, 0.001, 0.02, 1.0, 0.01) * vel


def snare(vel=1.0, length=0.22):
    n = int(length * SR)
    t = np.arange(n) / SR
    noise = RNG.standard_normal(n)
    noise = bandpass(noise, 900, 7500)
    tone = np.sin(2 * np.pi * (185.0 + 40 * np.exp(-t * 40)) * t) * 0.55
    env = np.exp(-t * 20.0)
    env2 = np.exp(-t * 55.0)
    return (noise * env + tone * env2) * 0.6 * vel


def hat(vel=1.0, length=0.07, open_hat=False):
    n = int((length if not open_hat else 0.28) * SR)
    t = np.arange(n) / SR
    x = highpass(RNG.standard_normal(n), 7000, 2)
    env = np.exp(-t * (75.0 if not open_hat else 15.0))
    return x * env * 0.5 * vel


def crash(vel=1.0):
    n = int(1.3 * SR)
    t = np.arange(n) / SR
    x = highpass(RNG.standard_normal(n), 3500, 2)
    env = np.exp(-t * 3.2) * (1.0 - np.exp(-t * 190.0))
    return x * env * 0.55 * vel


def tom(freq=120.0, vel=1.0, length=0.22):
    n = int(length * SR)
    t = np.arange(n) / SR
    f = freq * (0.65 + 0.7 * np.exp(-t * 16.0))
    ph = np.cumsum(f) / SR
    return np.sin(2 * np.pi * ph) * np.exp(-t * 14.0) * 0.7 * vel


def cymbal_swell(seconds=1.2):
    n = int(seconds * SR)
    t = np.arange(n) / SR
    x = highpass(RNG.standard_normal(n), 4500, 2)
    env = (t / seconds) ** 2.4
    env[-int(0.05 * SR):] *= np.linspace(1, 0, int(0.05 * SR))
    return x * env * 0.35


# ---------------------------------------------------------------------------
# Moteur musique
# ---------------------------------------------------------------------------
PENTA_MINOR_SCALE = [0, 2, 3, 5, 7, 8, 10]  # degrees 0..6
MAJOR_SCALE = [0, 2, 4, 5, 7, 9, 11]


def parse_bars(specs):
    bars = []
    for spec in specs:
        notes = []
        for tok in spec.split():
            p = [int(x) for x in tok.split(":")]
            step, deg = p[0], p[1]
            octv = p[2] if len(p) > 2 else 0
            dur = p[3] if len(p) > 3 else 2
            notes.append((step, deg, octv, dur))
        bars.append(notes)
    return bars


MOTIF_HERO = parse_bars([
    "0:0:0:2 2:4:0:2 4:0:1:2 6:6:0:2 8:4:0:2 10:2:0:2 12:4:0:2 14:3:0:2",
    "0:2:0:2 2:4:0:2 4:0:1:3 7:1:1:1 8:2:1:2 10:1:1:1 11:0:1:1 12:6:0:2 14:4:0:2",
    "0:5:0:2 2:0:1:2 4:2:1:2 6:0:1:2 8:5:0:2 10:6:0:2 12:0:1:3 15:6:0:1",
    "0:6:0:2 2:1:1:2 4:3:1:2 6:1:1:2 8:6:0:2 10:0:1:2 12:1:1:2 14:3:1:2",
    "0:4:1:2 2:2:1:2 4:0:1:2 6:4:0:2 8:0:1:2 10:2:1:2 12:4:1:4",
    "0:3:1:1 1:2:1:1 2:1:1:2 4:0:1:2 6:4:0:2 8:0:1:2 10:1:1:2 12:2:1:2 14:1:1:2",
    "0:0:1:2 2:3:1:2 4:5:1:2 6:4:1:2 8:3:1:2 10:0:1:2 12:5:0:2 14:6:0:2",
    "0:4:0:2 2:6:0:2 4:1:1:2 6:4:1:2 8:3:1:1 9:1:1:1 10:6:0:1 11:4:0:1 12:1:0:2 14:4:0:2",
])

MOTIF_BRIDGE = parse_bars([
    "0:4:1:4 4:2:1:2 6:0:1:2 8:4:1:4 12:6:1:4",
    "0:0:2:4 4:4:1:2 6:2:1:2 8:0:1:4 12:2:1:4",
    "0:6:1:4 4:4:1:2 6:2:1:2 8:0:1:4 12:4:1:4",
    "0:4:1:4 4:6:1:2 6:4:1:2 8:2:1:4 12:1:1:4",
    "0:0:1:2 2:4:1:2 4:0:2:2 6:4:1:2 8:2:2:2 10:4:1:2 12:0:2:4",
    "0:7:1:2 2:4:1:2 4:2:1:2 6:4:1:2 8:0:2:4 12:4:1:4",
    "0:5:1:2 2:0:2:2 4:3:1:2 6:0:2:2 8:5:1:2 10:0:2:2 12:4:1:4",
    "0:4:1:4 4:2:1:2 6:0:1:2 8:1:1:2 10:2:1:2 12:4:1:2 14:6:1:2",
])

MOTIF_DRIVE = parse_bars([
    "0:0:0:1 1:4:0:1 2:0:1:1 3:4:0:1 4:2:1:1 5:4:0:1 6:0:0:1 7:4:0:1 8:7:0:1 9:4:0:1 10:0:1:1 11:4:0:1 12:2:1:1 13:4:0:1 14:1:0:2",
    "0:2:0:1 1:4:0:1 2:2:0:1 3:0:0:1 4:4:0:2 6:2:0:1 7:4:0:1 8:0:0:1 9:4:0:1 10:2:1:2 12:0:1:2 14:4:0:2",
    "0:4:0:1 1:6:0:1 2:4:0:1 3:2:0:1 4:0:1:1 5:4:0:1 6:2:1:1 7:4:0:1 8:4:1:1 9:4:0:1 10:2:1:1 11:4:0:1 12:0:1:1 13:4:0:1 14:2:0:2",
    "0:0:0:1 1:2:0:1 2:4:0:1 3:2:0:1 4:0:0:2 6:4:0:2 8:6:0:1 9:4:0:1 10:2:0:1 11:1:0:1 12:0:0:4",
    "0:4:0:1 2:7:0:2 4:4:0:1 6:7:0:2 8:6:0:2 10:4:0:1 11:2:0:1 12:0:0:2 14:2:0:2",
    "0:2:0:1 1:4:0:1 2:0:1:2 4:4:0:1 5:2:0:1 6:0:0:1 7:2:0:1 8:4:0:2 10:7:0:2 12:4:0:2 14:0:0:2",
    "0:0:0:2 2:4:0:2 4:0:1:2 6:4:0:2 8:2:1:1 9:4:0:1 10:0:1:1 11:4:0:1 12:2:1:1 13:4:0:1 14:0:1:2",
    "0:2:0:1 1:4:0:1 2:7:0:2 4:4:0:1 5:2:0:1 6:0:0:2 8:2:0:1 9:4:0:1 10:7:0:2 12:4:0:1 13:2:0:1 14:0:0:2",
])

MOTIF_EPIC = parse_bars([
    "0:0:0:2 2:4:0:2 4:0:1:2 6:7:0:2 8:0:2:4 12:6:1:2 14:4:1:2",
    "0:7:0:2 2:4:0:2 4:0:1:2 6:4:0:2 8:2:1:4 12:4:1:2 14:2:1:2",
    "0:4:1:2 2:2:1:2 4:0:1:2 6:2:1:2 8:4:1:4 12:0:1:2 14:2:1:2",
    "0:1:0:2 2:4:0:2 4:1:1:2 6:4:0:2 8:6:1:4 12:4:1:2 14:1:1:2",
    "0:0:1:1 1:2:1:1 2:4:1:1 3:7:0:1 4:0:2:2 6:4:1:1 7:2:1:1 8:0:1:2 10:4:1:2 12:2:1:1 13:4:1:1 14:7:1:2",
    "0:4:1:1 1:2:1:1 2:0:1:2 4:2:1:2 6:4:1:2 8:7:1:2 10:4:1:2 12:2:1:1 13:0:1:1 14:2:1:2",
    "0:3:1:1 1:2:1:1 2:1:1:1 3:0:1:1 4:1:1:2 6:3:1:2 8:4:1:2 10:3:1:1 11:2:1:1 12:1:1:2 14:4:0:2",
    "0:1:0:2 2:4:0:2 4:6:0:2 6:4:0:2 8:1:1:2 10:4:0:2 12:6:1:4",
])

MOTIF_DARK = parse_bars([
    "0:0:0:1 1:0:0:1 2:2:0:1 3:0:0:1 4:4:0:1 5:0:0:1 6:2:0:1 7:0:0:1 8:0:1:1 9:0:0:1 10:4:0:1 11:0:0:1 12:2:1:1 13:4:0:1 14:2:0:1 15:0:0:1",
    "0:4:0:2 2:2:0:2 4:0:0:2 6:2:0:2 8:4:0:1 9:4:0:1 10:2:0:1 11:2:0:1 12:0:0:3 15:2:0:1",
    "0:0:0:1 2:0:0:1 4:4:0:1 6:0:0:1 8:2:0:1 10:0:0:1 12:4:0:1 14:2:0:1 15:0:0:1",
    "0:6:0:2 2:4:0:2 4:2:0:2 6:0:0:2 8:4:0:1 9:4:0:1 10:6:0:1 11:4:0:1 12:2:0:2 14:0:0:2",
    "0:0:1:1 1:0:1:1 2:4:0:1 3:0:1:1 4:0:1:1 5:0:1:1 6:2:1:1 7:0:1:1 8:4:0:1 9:4:0:1 10:2:0:1 11:0:0:1 12:4:0:1 13:4:0:1 14:6:0:1 15:4:0:1",
    "0:2:0:2 2:4:0:2 4:2:1:2 6:4:0:2 8:0:0:2 10:2:0:2 12:4:0:2 14:2:0:2",
    "0:0:0:1 2:2:0:1 4:4:0:1 6:2:0:1 8:0:1:1 10:2:0:1 12:4:0:1 14:6:0:1",
    "0:4:0:2 2:6:0:2 4:4:0:2 6:2:0:2 8:0:0:2 10:2:0:2 12:4:0:2 14:0:0:2",
])

BASS_PATTERNS = {
    "drive": [0, 0, 12, 0, 0, 0, 12, 0, 0, 0, 12, 0, 0, 7, 12, 7],
    "gallop": [0, None, 0, 0, 0, None, 0, 0, 0, None, 0, 0, 12, None, 12, 7],
    "octave": [0, 12, 0, 12, 0, 12, 0, 12, 0, 12, 0, 12, 0, 12, 7, 12],
    "pulse8": [0, None, 0, None, 0, None, 12, None, 0, None, 0, None, 0, None, 12, 7],
    "slow": [0, None, None, None, 0, None, None, None, 7, None, None, None, 12, None, 7, None],
    "boss": [0, 0, 12, 0, 0, 0, 12, 0, 0, 0, 12, 0, 12, 7, 12, 7],
}

DRUMS = {
    "light": ("x.......x.......", "....x.......x...", "x.x.x.x.x.x.x.x."),
    "half": ("x..x..x...x..x..", "....x.......x...", "x.x.x.x.x.x.x.x."),
    "full": ("x...x...x...x...", "....x.......x...", "xxxxxxxxxxxxxxxx"),
    "drive": ("x...x...x...x..x", "....x.......x...", "x.x.x.x.x.x.x.x."),
    "double": ("x.xxx.xxx.xxx.xx", "....x.......x...", "xxxxxxxxxxxxxxxx"),
    "break": ("x.....x...x.....", "....x.......x..x", "..x...x...x...x."),
    "build": ("x...x...x...x...", "....x.......x.x.", "x.x.x.x.x.x.x.x."),
}

ARP_PATTERNS = {
    "up": [0, 1, 2, 3, 4, 3, 2, 1, 0, 1, 2, 3, 5, 4, 3, 2],
    "wave": [0, 2, 1, 3, 2, 4, 3, 5, 4, 3, 2, 4, 3, 2, 1, 0],
    "drive": [0, 1, 2, 1, 3, 2, 1, 2, 0, 1, 2, 1, 4, 5, 3, 2],
    "dark": [0, 2, 0, 1, 0, 3, 0, 2, 0, 2, 0, 1, 4, 2, 3, 1],
    "high": [3, 2, 1, 0, 1, 2, 3, 4, 5, 4, 3, 2, 1, 2, 3, 4],
}


def render_music(
    name,
    bpm,
    tonic_midi,
    scale,
    chords,
    arrangement,
    sections,
    motif_a,
    motif_b=None,
    seed=1,
):
    """chords : liste (offset_demi_ton, qualité 'm'/'M') par mesure (cyclique)."""
    global RNG
    RNG = np.random.default_rng(seed)
    bars = len(arrangement)
    beat = 60.0 / bpm
    step_s = beat / 4.0
    bar_s = beat * 4.0
    total_s = bar_s * bars
    n = int(round(total_s * SR))
    L = np.zeros(n)
    R = np.zeros(n)

    for bar in range(bars):
        sec_name = arrangement[bar]
        sec = sections[sec_name]
        t0 = bar * bar_s
        chord_off, quality = chords[bar % len(chords)]
        root = tonic_midi + chord_off
        triad = [0, 3, 7] if quality == "m" else [0, 4, 7]
        chord_tones = triad + [12, 12 + triad[1], 12 + triad[2], 24]

        # --- Basse ---
        pat = BASS_PATTERNS[sec["bass"]]
        bass_root = root - 24
        for i, v in enumerate(pat):
            if v is None:
                continue
            dur = step_s * 0.88
            nt = synth_note(
                bass_root + v,
                dur,
                wave_type=sec.get("bass_wave", "saw"),
                duty=0.5,
                vib=0.0,
                attack=0.003,
                decay=0.08,
                sustain=0.62,
                release=0.02,
            )
            if sec["bass"] in ("gallop", "boss", "drive"):
                nt2 = synth_note(
                    bass_root + v,
                    dur,
                    wave_type="pulse",
                    duty=0.5,
                    vib=0.0,
                    attack=0.002,
                    decay=0.05,
                    sustain=0.5,
                    release=0.02,
                )
                nt = 0.55 * lowpass(nt, 520) + 0.45 * lowpass(nt2, 1400)
            else:
                nt = mix(0.7 * lowpass(nt, 480), 0.3 * lowpass(synth_note(bass_root + v, dur, wave_type="tri", release=0.02), 900))
            add_to(L, R, t0 + i * step_s, nt, gain=0.4 * sec.get("bass_gain", 1.0), pan=0.0)

        # --- Arpège ---
        if sec.get("arp", True):
            ap = ARP_PATTERNS[sec.get("arp_mode", "up")]
            arp_base = root + 12
            for i, idx in enumerate(ap):
                m = arp_base + chord_tones[idx % len(chord_tones)]
                nt = synth_note(
                    m,
                    step_s * 0.82,
                    wave_type="pulse",
                    duty=sec.get("duty", 0.25),
                    vib=0.0,
                    attack=0.002,
                    decay=0.05,
                    sustain=0.42,
                    release=0.02,
                )
                pan = -0.45 if i % 2 == 0 else 0.45
                add_echo(
                    L,
                    R,
                    t0 + i * step_s,
                    nt,
                    gain=0.105 * sec.get("arp_gain", 1.0),
                    pan=pan,
                    delay=step_s * 3,
                    feedback=0.3,
                    echoes=2,
                    wrap=True,
                )
            # seconde couche arp à l'octave pour les sections d'énergie max
            if sec.get("arp_high", False):
                ap2 = ARP_PATTERNS["high"]
                for i, idx in enumerate(ap2):
                    m = arp_base + 12 + chord_tones[idx % len(chord_tones)]
                    nt = synth_note(
                        m, step_s * 0.7, wave_type="pulse", duty=0.125, attack=0.001,
                        decay=0.03, sustain=0.28, release=0.015,
                    )
                    add_echo(L, R, t0 + i * step_s, nt, gain=0.05, pan=0.55 if i % 2 else -0.55,
                             delay=step_s * 2, feedback=0.25, echoes=2, wrap=True)

        # --- Nappe / pad ---
        if sec.get("pad", True):
            for k, off in enumerate(triad + [12]):
                for det, pan in [(-0.055, -0.55), (0.055, 0.55)]:
                    nt = synth_note(
                        root + 12 + off + det,
                        bar_s * 0.98,
                        wave_type="saw",
                        attack=0.12,
                        decay=0.4,
                        sustain=0.5,
                        release=0.2,
                    )
                    nt = lowpass(nt, 1500 + 500 * k)
                    add_to(L, R, t0, nt, gain=0.03, pan=pan)
            # quinte grave soutenue
            nt = synth_note(root - 12, bar_s * 0.95, wave_type="tri", attack=0.08, decay=0.3, sustain=0.55, release=0.2)
            add_to(L, R, t0, nt, gain=0.055, pan=0.0)

        # --- Lead ---
        motif_name = sec.get("lead")
        if motif_name:
            motif = motif_a if motif_name == "a" else (motif_b if motif_name == "b" else motif_a)
            mbar = bar % len(motif)
            oct_shift = sec.get("lead_octave", 0)
            for (step, deg, octv, dur) in motif[mbar]:
                semis = scale[deg % 7] + 12 * (deg // 7 + octv + oct_shift)
                m = tonic_midi + semis
                dur_s = dur * step_s * 0.9
                nt = synth_note(
                    m,
                    dur_s,
                    wave_type="pulse2",
                    duty=0.35 if sec.get("lead_duty") is None else sec["lead_duty"],
                    vib=0.007,
                    vib_rate=5.8,
                    attack=0.006,
                    decay=0.09,
                    sustain=0.68,
                    release=0.06,
                )
                nt = lowpass(nt, 5200)
                add_echo(
                    L,
                    R,
                    t0 + step * step_s,
                    nt,
                    gain=0.23 * sec.get("lead_gain", 1.0),
                    pan=0.06,
                    delay=beat * 0.75,
                    feedback=0.28,
                    echoes=3,
                    wrap=True,
                )
                # doublure à la quinte/tierce douce dans les sections climax
                if sec.get("lead_double", False):
                    nt2 = synth_note(m - 12, dur_s, wave_type="tri", vib=0.005, attack=0.01,
                                     decay=0.1, sustain=0.55, release=0.05)
                    add_to(L, R, t0 + step * step_s, nt2, gain=0.09, pan=-0.25)

        # --- Batterie ---
        dst = sec.get("drums", "full")
        kick_p, snare_p, hat_p = DRUMS[dst]
        if bar == bars - 1 or sec.get("fill_last", False):
            snare_p = "....x.......x.xx"
        crash_now = (bar == 0 and sec.get("crash", True)) or (
            bar > 0 and arrangement[bar - 1] != sec_name and sec.get("crash", True)
        )
        if crash_now:
            add_to(L, R, t0, crash(1.0), gain=0.3, pan=-0.15)
        for i, ch in enumerate(kick_p):
            if ch == "x":
                k = kick(1.0 if i % 4 == 0 else 0.8)
                add_to(L, R, t0 + i * step_s, k, gain=0.55 * sec.get("drum_gain", 1.0), pan=0.0)
            elif ch == "o":
                add_to(L, R, t0 + i * step_s, kick(0.5), gain=0.35, pan=0.0)
        for i, ch in enumerate(snare_p):
            if ch in ("x", "o"):
                vel = 1.0 if ch == "x" else 0.55
                add_to(L, R, t0 + i * step_s, snare(vel), gain=0.42 * sec.get("drum_gain", 1.0), pan=0.08)
        for i, ch in enumerate(hat_p):
            if ch == "x":
                add_to(L, R, t0 + i * step_s, hat(0.9 if i % 2 == 0 else 0.5), gain=0.2 * sec.get("drum_gain", 1.0), pan=-0.25 if i % 2 else 0.25)
            elif ch == "o":
                add_to(L, R, t0 + i * step_s, hat(0.7, open_hat=True), gain=0.18, pan=0.3)
        # Tom fill sur les 4 derniers temps de la dernière mesure
        if bar == bars - 1:
            for k, f in enumerate([170, 140, 115, 95]):
                add_to(L, R, t0 + (12 + k) * step_s, tom(f, 0.9), gain=0.4, pan=0.4 - k * 0.26)
        # Riser / cymbale montante avant les transitions
        if bar < bars - 1 and arrangement[bar + 1] != sec_name and sec.get("riser", False):
            add_to(L, R, t0 + bar_s * 0.45, cymbal_swell(bar_s * 0.55), gain=0.35, pan=0.0)

    # Master : léger lowpass + saturation + normalisation
    L = lowpass(L, 15500, 2)
    R = lowpass(R, 15500, 2)
    L = np.tanh(L * 1.15) * 0.88
    R = np.tanh(R * 1.15) * 0.88
    peak = max(np.max(np.abs(L)), np.max(np.abs(R)), 1e-6)
    scale_g = 0.94 / peak if peak > 0.94 else 1.0
    write_ogg(name, np.stack([L * scale_g, R * scale_g]))


# ---------------------------------------------------------------------------
# Définition des musiques
# ---------------------------------------------------------------------------
def build_music_intro():
    # "Neon Vanguard" — thème cracktro/demo-scene original, A mineur, 128 BPM
    sections = {
        "A": dict(bass="octave", arp_mode="up", lead="a", drums="light", pad=True, duty=0.25, bass_wave="pulse", arp_gain=0.9),
        "A2": dict(bass="drive", arp_mode="up", lead="a", drums="full", pad=True, duty=0.25, bass_wave="saw", arp_high=True, lead_gain=1.05),
        "B": dict(bass="pulse8", arp_mode="wave", lead="b", drums="half", pad=True, duty=0.5, bass_wave="tri", arp_gain=1.1, lead_gain=0.95, riser=True),
        "C": dict(bass="drive", arp_mode="up", lead="a", drums="drive", pad=True, duty=0.25, bass_wave="saw", arp_high=True, lead_gain=1.1, lead_double=True),
    }
    arrangement = ["A"] * 8 + ["A2"] * 8 + ["B"] * 8 + ["C"] * 8
    chords = [(0, "m"), (0, "m"), (-4, "M"), (-2, "M"), (0, "m"), (0, "m"), (5, "m"), (7, "m")]
    render_music("music_intro.ogg", 128, 69, PENTA_MINOR_SCALE, chords, arrangement, sections, MOTIF_HERO, MOTIF_BRIDGE, seed=11)


def build_music_ch1():
    sections = {
        "A": dict(bass="drive", arp_mode="drive", lead="a", drums="drive", pad=True, duty=0.25, bass_wave="saw", arp_gain=0.95),
        "B": dict(bass="gallop", arp_mode="wave", lead="b", drums="half", pad=True, duty=0.5, bass_wave="tri", lead_octave=1, riser=True),
        "C": dict(bass="drive", arp_mode="drive", lead="a", drums="double", pad=True, duty=0.25, bass_wave="saw", arp_high=True, lead_double=True),
    }
    arrangement = ["A"] * 8 + ["B"] * 8 + ["C"] * 8
    chords = [(0, "m"), (-4, "M"), (3, "M"), (-2, "M")]
    render_music("music_ch1.ogg", 150, 64, PENTA_MINOR_SCALE, chords, arrangement, sections, MOTIF_DRIVE, MOTIF_EPIC, seed=22)


def build_music_ch2():
    sections = {
        "A": dict(bass="gallop", arp_mode="dark", lead="a", drums="drive", pad=True, duty=0.125, bass_wave="saw", arp_gain=0.85),
        "B": dict(bass="slow", arp_mode="dark", lead="b", drums="break", pad=True, duty=0.5, bass_wave="tri", lead_gain=0.9, riser=True),
        "C": dict(bass="boss", arp_mode="dark", lead="a", drums="double", pad=True, duty=0.125, bass_wave="saw", arp_high=True, lead_double=True, lead_gain=1.05),
    }
    arrangement = ["A"] * 8 + ["B"] * 8 + ["C"] * 8
    chords = [(0, "m"), (0, "m"), (-4, "M"), (-2, "M"), (0, "m"), (0, "m"), (-7, "m"), (-5, "m")]
    render_music("music_ch2.ogg", 156, 62, PENTA_MINOR_SCALE, chords, arrangement, sections, MOTIF_DARK, MOTIF_DRIVE, seed=33)


def build_music_ch3():
    sections = {
        "A": dict(bass="drive", arp_mode="wave", lead="a", drums="drive", pad=True, duty=0.25, bass_wave="saw", arp_gain=1.0),
        "B": dict(bass="gallop", arp_mode="up", lead="a", drums="half", pad=True, duty=0.5, bass_wave="tri", lead_octave=1, riser=True),
        "C": dict(bass="drive", arp_mode="up", lead="a", drums="double", pad=True, duty=0.25, bass_wave="saw", arp_high=True, lead_double=True, lead_gain=1.1),
    }
    arrangement = ["A"] * 8 + ["B"] * 8 + ["C"] * 8
    chords = [(0, "m"), (-4, "M"), (3, "M"), (-2, "M")]
    render_music("music_ch3.ogg", 160, 60, PENTA_MINOR_SCALE, chords, arrangement, sections, MOTIF_EPIC, MOTIF_HERO, seed=44)


def build_music_boss():
    sections = {
        "A": dict(bass="boss", arp_mode="dark", lead="a", drums="drive", pad=True, duty=0.125, bass_wave="saw", arp_high=True),
        "B": dict(bass="gallop", arp_mode="dark", lead="a", drums="double", pad=True, duty=0.25, bass_wave="saw", lead_octave=1, riser=True),
        "C": dict(bass="boss", arp_mode="drive", lead="a", drums="double", pad=True, duty=0.125, bass_wave="saw", arp_high=True, lead_double=True, lead_gain=1.1),
    }
    arrangement = ["A"] * 8 + ["B"] * 8 + ["C"] * 8
    chords = [(0, "m"), (0, "m"), (-4, "M"), (-2, "M"), (0, "m"), (0, "m"), (-4, "M"), (-2, "M")]
    render_music("music_boss.ogg", 174, 62, PENTA_MINOR_SCALE, chords, arrangement, sections, MOTIF_DARK, MOTIF_DRIVE, seed=55)


# ---------------------------------------------------------------------------
# Effets sonores
# ---------------------------------------------------------------------------
def sfx_shoot_tone(f_start, f_end, dur, wave_type="pulse", duty=0.35, gain=0.7, noise=0.1, length=None):
    n = int((length or dur) * SR)
    t = np.arange(n) / SR
    f = f_end + (f_start - f_end) * np.exp(-t * (30.0 / max(dur, 1e-3)))
    x = osc(wave_type, f, n, duty=duty) * np.exp(-t * (5.0 / max(dur, 1e-3)))
    x += RNG.standard_normal(n) * np.exp(-t * 120.0) * noise
    x[: int(0.002 * SR)] *= np.linspace(0, 1, int(0.002 * SR))
    x = highpass(x, 180)
    return np.tanh(x * 1.3) * gain


def sfx_explosion(dur=0.4, sub=180.0, bright=1.0, gain=0.9):
    n = int(dur * SR)
    t = np.arange(n) / SR
    noise = RNG.standard_normal(n)
    # bruit filtré qui s'assombrit
    body = lowpass(noise, 1800 * bright, 2) * np.exp(-t * (7.0 / dur))
    rumble = np.sin(2 * np.pi * np.cumsum(sub * (0.35 + 0.65 * np.exp(-t * 12.0)) / SR)) * np.exp(-t * (6.0 / dur))
    crackle = bandpass(RNG.standard_normal(n), 1200, 5000) * np.exp(-t * 35.0) * 0.5
    x = body * 0.8 + rumble * 0.85 + crackle
    x[: int(0.004 * SR)] *= np.linspace(0, 1, int(0.004 * SR))
    return np.tanh(x * 1.2) * gain


def sfx_arp(notes, step_s, wave_type="pulse", duty=0.25, gain=0.6, tail=0.25):
    total = int((len(notes) * step_s + tail) * SR)
    out = np.zeros(total)
    for i, m in enumerate(notes):
        nt = synth_note(m, step_s * 0.9, wave_type=wave_type, duty=duty, decay=0.06, sustain=0.55, release=0.08)
        s = int(i * step_s * SR)
        e = min(total, s + len(nt))
        out[s:e] += nt[: e - s]
    return out * gain


def build_sfx():
    def w(name, mono, gain=1.0):
        write_wav(os.path.join(OUT, name), mono * gain)

    # Armes
    w("shoot_pulse.wav", sfx_shoot_tone(1650, 520, 0.09, "pulse", 0.5, 0.55, 0.14), 0.55)
    w("shoot_spread.wav", sfx_shoot_tone(1100, 420, 0.12, "pulse2", 0.3, 0.5, 0.2), 0.5)
    w("shoot_laser.wav", sfx_shoot_tone(2800, 650, 0.16, "saw", 0.5, 0.55, 0.22) + 0.25 * sfx_shoot_tone(3600, 1100, 0.12, "pulse", 0.25, 0.4, 0.0, 0.16), 0.55)
    # whoosh missile
    n = int(0.24 * SR)
    t = np.arange(n) / SR
    wh = bandpass(RNG.standard_normal(n), 500, 2600) * np.sin(np.pi * np.clip(t / 0.24, 0, 1)) ** 1.6
    wh += np.sin(2 * np.pi * np.cumsum(95 + 60 * np.exp(-t * 18)) / SR) * np.exp(-t * 18) * 0.5
    w("shoot_homing.wav", wh * 0.7, 0.65)
    w("shoot_force.wav", sfx_shoot_tone(1900, 760, 0.08, "pulse", 0.125, 0.55, 0.1), 0.45)
    # Impact / dégâts
    n = int(0.07 * SR)
    t = np.arange(n) / SR
    hit = highpass(RNG.standard_normal(n), 1800) * np.exp(-t * 70) + np.sin(2 * np.pi * 2600 * t) * np.exp(-t * 55) * 0.5
    w("hit.wav", hit * 0.7, 0.45)
    w("explode_small.wav", sfx_explosion(0.38, 190, 0.85, 0.9), 0.7)
    w("explode_big.wav", sfx_explosion(0.95, 110, 1.15, 1.0), 0.85)
    w("boss_explode.wav", sfx_explosion(2.2, 75, 1.0, 1.0) * 1.1, 0.95)
    # Power-up / bonus
    arp = mix(sfx_arp([76, 79, 83, 88], 0.055, "pulse", 0.25, 0.55, 0.18), sfx_arp([88, 95], 0.05, "pulse2", 0.125, 0.3, 0.12))
    w("powerup.wav", arp, 0.7)
    w("repair.wav", sfx_arp([72, 76, 79, 84, 88], 0.06, "tri", 0.5, 0.6, 0.3), 0.65)
    # Dégâts joueur
    n = int(0.55 * SR)
    t = np.arange(n) / SR
    gl = highpass(RNG.standard_normal(n), 600) * np.exp(-t * 9.0) * 0.7
    gl += osc("saw", 520 * np.exp(-t * 2.4) + 60, n) * 0.35 * np.exp(-t * 4.0)
    w("player_hit.wav", np.tanh(gl * 1.5), 0.8)
    n = int(1.3 * SR)
    t = np.arange(n) / SR
    dth = sfx_explosion(1.3, 85, 1.0, 0.95) + osc("saw", 420 * np.exp(-t * 1.8) + 35, n) * 0.25 * np.exp(-t * 2.0)
    w("player_death.wav", np.tanh(dth * 1.1), 0.85)
    # Alarme boss
    n = int(1.5 * SR)
    t = np.arange(n) / SR
    al = np.zeros(n)
    for k in range(4):
        s = int(k * 0.36 * SR)
        m = int(0.28 * SR)
        tt = np.arange(m) / SR
        f = 430 + 90 * np.sin(2 * np.pi * 5.5 * tt) - 35 * tt
        tone = osc("pulse", f, m, duty=0.4) * 0.5 + osc("saw", f * 0.5, m) * 0.35
        env = np.minimum(1.0, tt / 0.015) * np.minimum(1.0, (0.28 - tt) / 0.04)
        e = min(n, s + m)
        al[s:e] += (tone * env)[: e - s]
    w("boss_alarm.wav", lowpass(np.tanh(al * 1.5), 4200), 0.65)
    # Phase boss : montée + impact
    n = int(0.8 * SR)
    t = np.arange(n) / SR
    ph = osc("saw", 160 + 520 * (t / 0.8) ** 1.6, n) * 0.35 * np.minimum(1.0, t / 0.05) * np.minimum(1.0, (0.8 - t) / 0.02)
    ph += sfx_explosion(0.8, 120, 1.1, 0.6)
    w("boss_phase.wav", np.tanh(ph * 1.2), 0.75)
    # Fin de chapitre / game over / victoire
    w("chapter_clear.wav", mix(sfx_arp([64, 67, 71, 76, 79, 83, 88], 0.11, "pulse", 0.25, 0.55, 0.6), sfx_arp([76, 79, 88], 0.14, "pulse2", 0.5, 0.3, 0.6) * 0.6), 0.7)
    go = sfx_arp([69, 65, 62, 57, 53, 50, 45], 0.22, "pulse", 0.35, 0.55, 0.8)
    w("game_over.wav", go, 0.7)
    vn = mix(sfx_arp([60, 64, 67, 72, 76, 79, 84], 0.12, "pulse", 0.25, 0.5, 0.5), sfx_arp([84, 88, 91, 96], 0.11, "pulse2", 0.25, 0.4, 0.7))
    w("victory.wav", vn, 0.75)
    # Ui
    w("ui_start.wav", sfx_arp([69, 76, 81, 88], 0.045, "pulse", 0.25, 0.5, 0.2), 0.6)


if __name__ == "__main__":
    build_sfx()
    # Le thème du menu (music_intro.ogg) vient désormais de MAK.XM fourni par le joueur :
    # utiliser `python3 tools/import_xm.py` pour le régénérer (ne pas appeler build_music_intro).
    build_music_ch1()
    build_music_ch2()
    build_music_ch3()
    build_music_boss()
    print("[audio] terminé ->", OUT)
