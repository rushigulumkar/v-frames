"""Speak a text with Mithi v2. v-frames runs this: speak.py FOLDER LANGUAGE VOICE OUT, with the text on the standard input."""

import os
import sys

folder, language, voice, out = sys.argv[1:5]
sys.stdin.reconfigure(encoding="utf-8")
text = sys.stdin.read()
sys.path.insert(0, folder)

import torch  # noqa: E402

# the other half of the computer stays free for the editor
torch.set_num_threads(max(1, min(8, (os.cpu_count() or 2) // 2)))

from run import Mithi  # noqa: E402

speaker = Mithi(folder, device="cpu")
speaker.save(speaker.synthesize(text, lang=language, voice=voice), out)
