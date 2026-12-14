"""Build the game's prerecorded VOICEVOX guidance from a local engine."""

import argparse
from concurrent.futures import ThreadPoolExecutor
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess
from urllib.parse import urlencode
from urllib.request import Request, urlopen
import wave


ROOT = Path(__file__).resolve().parents[1]
AUDIO = ROOT / "assets" / "audio"
SCRIPT = AUDIO / "voice_script.tsv"
CACHE = ROOT / "target" / "voicevox-clips"
SETTINGS = {
    "speedScale": 0.96,
    "prePhonemeLength": 0.08,
    "postPhonemeLength": 0.13,
    "outputSamplingRate": 24000,
    "outputStereo": False,
}


def request(base, endpoint, params=None, data=None, post=False):
    url = base.rstrip("/") + "/" + endpoint
    if params:
        url += "?" + urlencode(params)
    encoded = json.dumps(data).encode("utf-8") if data is not None else None
    if post and encoded is None:
        encoded = b""
    form = Request(url, data=encoded, headers={"Content-Type": "application/json"} if data is not None else {})
    with urlopen(form, timeout=90) as response:
        return response.read()


def rows():
    entries = {}
    for line in SCRIPT.read_text(encoding="utf-8").splitlines():
        if not line or line.startswith("#"):
            continue
        key, text = line.split("\t", 1)
        if key in entries or not re.fullmatch(r"[a-z0-9_.]+", key) or not text.strip():
            raise ValueError(f"Invalid or duplicate voice cue: {key}")
        entries[key] = text
    return entries


def build(args):
    version = json.loads(request(args.engine, "version"))
    speakers = json.loads(request(args.engine, "speakers"))
    style = next(
        style["id"]
        for speaker in speakers
        if speaker["name"] == "ずんだもん"
        for style in speaker["styles"]
        if style["name"] == "ノーマル"
    )
    entries = rows()
    CACHE.mkdir(parents=True, exist_ok=True)
    print(f"VOICEVOX {version}, style {style}, {len(entries)} cues", flush=True)

    def make(text):
        digest = hashlib.sha256(
            json.dumps((version, style, SETTINGS, "mp3-v1-32k", text), ensure_ascii=False).encode()
        ).hexdigest()
        file = CACHE / f"{digest}.mp3"
        if file.is_file():
            return file.read_bytes()
        query = json.loads(request(args.engine, "audio_query", {"text": text, "speaker": style}, post=True))
        query.update(SETTINGS)
        pcm = request(args.engine, "synthesis", {"speaker": style}, query)
        with wave.open(io.BytesIO(pcm)) as wav:
            if wav.getnframes() < 1000 or wav.getnchannels() != 1:
                raise ValueError("VOICEVOX returned incomplete or unexpected audio")
        encoded = subprocess.run(
            [
                "ffmpeg", "-hide_banner", "-loglevel", "error", "-i", "pipe:0",
                "-map_metadata", "-1", "-c:a", "libmp3lame", "-b:a", "32k",
                "-id3v2_version", "0", "-write_xing", "0", "-f", "mp3", "pipe:1",
            ],
            input=pcm, capture_output=True, check=True,
            creationflags=getattr(subprocess, "CREATE_NO_WINDOW", 0),
        ).stdout
        if len(encoded) < 200 or encoded[0] != 0xFF:
            raise ValueError("FFmpeg returned incomplete voice audio")
        file.write_bytes(encoded)
        return encoded

    unique = list(dict.fromkeys(entries.values()))
    ranges = {}
    bank = bytearray()
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        for number, (text, clip) in enumerate(zip(unique, pool.map(make, unique)), 1):
            ranges[text] = (len(bank), len(clip))
            bank.extend(clip)
            if number % 10 == 0 or number == len(unique):
                print(f"Encoded {number}/{len(unique)} voices", flush=True)
    index = "".join(f"{key}\t{ranges[text][0]}\t{ranges[text][1]}\n" for key, text in entries.items()).encode("utf-8")
    temporary = AUDIO / "voice_guides.bin.tmp"
    with temporary.open("wb") as output:
        output.write(len(index).to_bytes(4, "little"))
        output.write(index)
        output.write(bank)
    temporary.replace(AUDIO / "voice_guides.bin")
    print(f"Packed {len(entries)} cues in {len(bank):,} bytes", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--engine", default="http://127.0.0.1:50021")
    parser.add_argument("--workers", type=int, default=3)
    build(parser.parse_args())
