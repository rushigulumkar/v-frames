"""Maya 2 Native with 8-bit weights, inside its makers' own engine: https://github.com/MayaResearch/maya2-native

    maya8.py pack FOLDER      make the small file, once; it takes the place of the big ones
    maya8.py speak FOLDER     then one JSON line for each text on the standard input: {"text", "language", "voice", "out"}

Each answer is one JSON line on the standard output: {"ready": true}, {"done": out} or {"error": why}.
"""

import glob
import json
import os
import sys
import threading
import time

import torch
import torch.nn as nn
import torch.nn.functional as F

sys.modules.setdefault("maya8", sys.modules[__name__])  # the small file names its parts by this module


class Linear8(nn.Module):
    """A layer with 8-bit weights and one scale for each output. Whole numbers up to 127 fit exactly
    into 16-bit floats, so nothing is rounded but the weights themselves."""

    def __init__(self, old):
        super().__init__()
        weight = old.weight.data.float()
        scale = (weight.abs().amax(1, keepdim=True) / 127).clamp_min(1e-12)
        self.register_buffer("small", torch.round(weight / scale).clamp(-127, 127).to(torch.int8))
        self.scale = (scale[:, 0] * 128).clone()  # not a buffer: a change to 16 bits must not round it
        self.bias = None if old.bias is None else nn.Parameter(old.bias.data.clone(), requires_grad=False)

    def _apply(self, fn, recurse=True):
        super()._apply(fn, recurse)
        self.scale = self.scale.to(self.small.device)
        return self

    def forward(self, x):
        y = F.linear(x, self.small.to(x.dtype) / 128).float() * self.scale
        return (y if self.bias is None else y + self.bias).to(x.dtype)


Linear8.__module__ = "maya8"


def shrink(module, least=1_000_000):
    for name, child in list(module.named_children()):
        if type(child) is nn.Linear and child.weight.numel() >= least:
            setattr(module, name, Linear8(child))
        else:
            shrink(child, least)


def free_memory():
    """In MB, or a lot where the system doesn't say."""
    try:
        with open("/proc/meminfo") as lines:
            return int(next(line for line in lines if line.startswith("MemAvailable")).split()[1]) // 1024
    except OSError:
        return 1 << 20


def guard(least):
    """When the computer runs short of memory, this program ends, and not the editor."""
    try:
        with open("/proc/self/oom_score_adj", "w") as score:
            score.write("1000")
    except OSError:
        pass

    def watch():
        while True:
            if free_memory() < least:
                print("The computer has too little free memory. Close other programs, then try again.", file=sys.stderr, flush=True)
                os._exit(9)
            time.sleep(0.05)

    threading.Thread(target=watch, daemon=True).start()


def pack(folder):
    import tts.model.load_s3 as loading
    from maya3 import engine, hub

    if free_memory() < 7500:
        sys.exit("Preparing the voices needs about 8 GB of free memory for a minute. Close other programs, then try again.")
    guard(600)
    paths = hub.resolve(folder)
    settings = {"model": {"backbone": str(paths["backbone_dir"]), "attn": "sdpa"}, "data": {"max_tokens": 8192}}
    torch.set_default_dtype(torch.bfloat16)  # built in half size: the full size takes 10 GB
    whole, about = loading.load_model_for_eval(str(paths["ckpt"]), device="cpu", dtype=torch.bfloat16, cfg=settings, config=str(engine.ROOT / "configs/s3_fresh_v1.yaml"), amortize_frac=1.0, require_anchor=True, verbose=False)
    torch.set_default_dtype(torch.float32)
    shrink(whole.backbone.lm.model)
    shrink(whole.depth.groups)
    file = os.path.join(folder, "model.pt")
    torch.save({"model": whole, "about": about}, file + ".half")
    os.replace(file + ".half", file)
    for big in glob.glob(os.path.join(folder, "model*.safetensors*")):
        os.remove(big)


def speak(folder):
    import tts.model.load_s3 as loading

    guard(500)

    def load(*_, **__):
        packed = torch.load(os.path.join(folder, "model.pt"), map_location="cuda", weights_only=False, mmap=True)  # our own file, made by pack()
        whole = packed["model"]
        depth = whole.depth

        def only_speaker():
            """The engine wants full precision only for the speaker, and drops the rest after its own copy."""
            for name, child in depth.named_children():
                if name.startswith("spk_proj"):
                    child.float()
            return depth

        depth.float = only_speaker
        return whole, packed["about"]

    loading.load_model_for_eval = load
    from maya3 import Maya3TTS

    answers, sys.stdout = sys.stdout, sys.stderr  # the engine prints too
    voice = Maya3TTS.from_pretrained(folder, max_seats=1, capacity=1024, max_inline_rows=0, fuse_proj=False, fuse_rope=False)
    torch.cuda.empty_cache()

    def answer(what):
        print(json.dumps(what, ensure_ascii=False), file=answers, flush=True)

    import soundfile

    answer({"ready": True, "memory": round(torch.cuda.memory_reserved() / 1e9, 2)})
    for line in sys.stdin:
        wanted = json.loads(line)
        try:
            sound = voice.generate(wanted["text"], lang=wanted["language"], voice=wanted["voice"], normalize=True)
            soundfile.write(wanted["out"], sound, 24000, subtype="PCM_16")
            answer({"done": wanted["out"]})
        except Exception as problem:  # noqa: BLE001 - the next text may work
            answer({"error": str(problem) or type(problem).__name__})
    voice.close()


if __name__ == "__main__":
    sys.stdin.reconfigure(encoding="utf-8")
    sys.stdout.reconfigure(encoding="utf-8")
    {"pack": pack, "speak": speak}[sys.argv[1]](sys.argv[2])
