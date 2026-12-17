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
    from live_terminal import drive
    prompts = ["/drift 月00 | 月0", "/distance 1", "/drift", "/near",
               "/drift 月01", "/back", "/trail 2", "/leave", "/back",
               "/distance 0", "/drift", "/trail clear", "/near", "/random", "/trail"]
    items = [json.loads(line) for line in drive([pi, "--json", "--dry-run"], prompts, env)]
    assert len(items) == len(prompts)
    assert [i for i, v in enumerate(items) if not v["ok"]] == [12]
    r = [v.get("result") for v in items]
    assert r[0]["union"] == 100 and r[2]["detour"] and not r[3]["detour"]
    assert r[5]["current"] == 1 and r[6]["current"] == 2 and r[7]["current"] is None
    assert r[8]["direction"] == ["月01"] and not r[10]["detour"]
    assert not r[11]["trail"] and not r[14]["trail"] and r[14]["distance"] == 0.25
    # One unique off-topic row, then cross the machine-v1 page boundary.
    (music / "Wind - Sun.wav").touch()
    for n in (255, 256, 257, 258):
        (music / f"春 - 月{n}.wav").touch()
        if n == 255:
            for i in range(153):
                (music / f"春 - 月extra{i}.wav").touch()
        prompts = ["/drift 月 | 春", "/far", "/near", "/trail"]
        rows = [json.loads(x)["result"] for x in drive([pi, "--json", "--dry-run"], prompts, env)]
        assert rows[0]["union"] == n-1 == rows[2]["union"]
        assert rows[1]["basis"] == "outside visible cues" and rows[1]["total"] == 1
        assert rows[3]["current"] == 1
    assert run(mzk, "player", "status") == "stopped"
    print(run(pi, "--version"), run(mzk, "--version"), "offline joint smoke passed")
