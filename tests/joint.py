"""Offline joint smoke against extracted mzkPi and mzk releases. No provider requests."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

pi, mzk = (str(Path(p).resolve(strict=True)) for p in sys.argv[1:])
with tempfile.TemporaryDirectory() as folder:
    root = Path(folder)
    env = dict(os.environ, MZKPI_MZK=mzk, LOCALAPPDATA=folder,
               XDG_CONFIG_HOME=folder, XDG_RUNTIME_DIR=folder,
               MZKPI_CONFIG=str(root / "broken.json"), MZK_MPV="missing")
    for key in ("JAMENDO_CLIENT_ID", "OPENAI_API_KEY"):
        env.pop(key, None)

    def run(*args):
        return subprocess.check_output(args, env=env, timeout=30).decode().strip()

    caps = json.loads(run(mzk, "machine-v1", '{"op":"capabilities"}'))
    assert caps["api"] == 1 and "jamendo_retry" in caps["result"]["features"]
    music = root / "音乐"
    music.mkdir()
    for i in range(100):
        (music / f"春 - 月{i:03}.wav").touch()
    run(mzk, "library", "add", music)
    (root / "broken.json").write_text("{")
    assert json.loads(run(pi, "--json", "--random", "--dry-run"))["result"]["total"] == 100
    env.pop("MZKPI_CONFIG")
    result = json.loads(run(pi, "--json", "--skill", "music-exploration",
                            "--dry-run", "-p", "帮我探索新的音乐"))["result"]
    assert result["strategy"] == "exploration" and result["total"] == 100
    assert run(mzk, "player", "status") == "stopped"
    print(run(pi, "--version"), run(mzk, "--version"), "offline joint smoke passed")
