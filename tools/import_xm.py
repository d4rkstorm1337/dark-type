#!/usr/bin/env python3
"""Convertit le module FastTracker II MAK.XM en OGG pour la musique du menu.

Pipeline : openmpt123 (libopenmpt, rendu fidèle des samples/tracker) -> WAV 44,1 kHz
stéréo -> ffmpeg (Vorbis q6) -> assets/audio/music_intro.ogg.

Le fichier source MAK.XM (titre interne « class05 », 125 BPM, 1:39.84) est fourni
par le joueur à la racine du projet. Relancer ce script régénère l'OGG.
"""
import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_IN = ROOT / "MAK.XM"
DEFAULT_OUT = ROOT / "assets" / "audio" / "music_intro.ogg"


def main() -> None:
    ap = argparse.ArgumentParser(description="MAK.XM -> assets/audio/music_intro.ogg")
    ap.add_argument("--input", default=str(DEFAULT_IN), help="module XM source")
    ap.add_argument("--output", default=str(DEFAULT_OUT), help="OGG de sortie")
    ap.add_argument("--gain", type=float, default=0.0, help="gain openmpt123 en dB")
    ap.add_argument("--quality", type=int, default=6, help="qualité Vorbis (ffmpeg -q:a)")
    ap.add_argument("--sample-rate", type=int, default=44100)
    args = ap.parse_args()

    src = Path(args.input)
    out = Path(args.output)
    if not src.is_file():
        sys.exit(f"[xm] source introuvable : {src}")
    if shutil.which("openmpt123") is None:
        sys.exit("[xm] openmpt123 introuvable (paquet libopenmpt / openmpt123)")
    if shutil.which("ffmpeg") is None:
        sys.exit("[xm] ffmpeg introuvable")
    out.parent.mkdir(parents=True, exist_ok=True)

    tmp_dir = Path("/tmp/opencode")
    tmp_dir.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="xm-", dir=str(tmp_dir)) as td:
        wav = Path(td) / "menu.wav"
        cmd = [
            "openmpt123",
            "--batch",
            "--force",
            "--quiet",
            "--banner",
            "0",
            "--no-progress",
            "--no-meters",
            "--no-details",
            "--samplerate",
            str(args.sample_rate),
            "--channels",
            "2",
            "-o",
            str(wav),
        ]
        if abs(args.gain) > 1e-6:
            cmd += ["--gain", str(args.gain)]
        cmd.append(str(src))
        print("[xm] rendu libopenmpt :", src.name)
        subprocess.run(cmd, check=True)
        if not wav.is_file():
            sys.exit("[xm] openmpt123 n'a pas produit de WAV")

        print(f"[xm] encodage OGG Vorbis q{args.quality} -> {out}")
        subprocess.run(
            [
                "ffmpeg",
                "-y",
                "-loglevel",
                "error",
                "-i",
                str(wav),
                "-c:a",
                "libvorbis",
                "-q:a",
                str(args.quality),
                str(out),
            ],
            check=True,
        )
    print(f"[xm] OK : {out} ({out.stat().st_size / 1024:.0f} Ko)")


if __name__ == "__main__":
    main()
