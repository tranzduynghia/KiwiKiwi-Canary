"""Differential tests against the frozen pre-integration Python implementation."""
import random
import subprocess
import sys
import pytest

from _chunk_text_rust import chunk_text
from tests.chunk_text_reference import chunk_text as reference


def test_rust_chunk_text_matches_python():
    rng = random.Random(20261211)
    alphabet = ["a", " ", "\n", "\r", "\t", "`", "```", "😀", "é", "\u0301", "\u2003", "\x1c", "\x85"]
    cases = [(s, limit) for s in ["", " \n", "\x1c", "😀" * 2001, "```python\n" + "x" * 4000 + "\n```", "`" * 2200, "a" * 16 + "\n\n" + "b" * 25] for limit in [-100, 20, 21, 1900, 1988, 3000]]
    cases += [("".join(rng.choices(alphabet, k=rng.randrange(0, 500))), rng.choice([-1, 20, 21, 30, 100, 1900, 1988, 9999])) for _ in range(1000)]
    for text, limit in cases:
        assert chunk_text(text, limit) == reference(text, limit), (text, limit)


@pytest.mark.parametrize("limit", ["25", 25.9, -10**100, 10**100, True])
def test_python_limit_conversion(limit):
    assert chunk_text("x" * 100, limit) == reference("x" * 100, limit)


def test_defaults_invalid_limit_and_direct_bot_binding():
    from app.features.chat import commands
    from app.core import utils

    assert commands.chunk_text is chunk_text is utils.chunk_text
    assert chunk_text("hello") == ["hello"]
    with pytest.raises(TypeError):
        chunk_text("hello", None)
    with pytest.raises(ValueError):
        chunk_text("hello", "invalid")


def test_missing_extension_fails_without_python_fallback():
    result = subprocess.run(
        [sys.executable, "-S", "-c", "import app.core.utils"],
        capture_output=True,
        text=True,
    )
    assert result.returncode != 0
    assert "_chunk_text_rust" in result.stderr
