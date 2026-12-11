"""Differential test of the standalone Rust port against the Python source."""
import random
import subprocess
from pathlib import Path

from app.core.utils import chunk_text


def test_rust_chunk_text_matches_python():
    root = Path(__file__).resolve().parents[1]
    subprocess.run(["cargo", "build", "--quiet", "--manifest-path", str(root / "chunk_text_rust/Cargo.toml"), "--example", "differential"], check=True)
    import os
    binary = root / "chunk_text_rust/target/debug/examples" / ("differential.exe" if os.name == "nt" else "differential")
    rng = random.Random(20261211)
    alphabet = ["a", " ", "\n", "\r", "\t", "`", "```", "😀", "é", "\u0301", "\u2003", "\x1c", "\x85"]
    cases = [(s, limit) for s in ["", " \n", "\x1c", "😀" * 2001, "```python\n" + "x" * 4000 + "\n```", "`" * 2200, "a" * 16 + "\n\n" + "b" * 25] for limit in [-100, 20, 21, 1900, 1988, 3000]]
    cases += [("".join(rng.choices(alphabet, k=rng.randrange(0, 500))), rng.choice([-1, 20, 21, 30, 100, 1900, 1988, 9999])) for _ in range(1000)]
    request = "".join(f"{limit} {text.encode().hex()}\n" for text, limit in cases)
    result = subprocess.run([str(binary)], input=request, text=True, capture_output=True, check=True, encoding="utf-8")
    lines = result.stdout.splitlines()
    assert len(lines) == len(cases)
    for (text, limit), line in zip(cases, lines):
        actual = [bytes.fromhex(value).decode() for value in line.split()]
        assert actual == chunk_text(text, limit), (text, limit, actual)
