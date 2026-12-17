"""Opt-in live Chat Completions check. May incur provider charges. No playback."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

# Literal test labels only. These empty files have no inferred audio features.
CASES = [
    ("请播放本地曲目《月》，歌名是月", "direct"),
    ("随机播放一首钢琴曲", "guided"),
    ("播放一些爵士乐", "guided"),
    ("Play the local song titled 月.", "direct"),
    ("Shuffle local music matching piano.", "guided"),
    ("Explore local jazz with artist diversity.", "exploration"),
    ("What is the current playback status?", "stopped"),
]


def main():
    session = sys.argv[1:2] == ["--live-session"]
    if len(sys.argv) != 4 or not (session or sys.argv[1] == "--live"):
        sys.exit("usage: python tests/live_model.py (--live|--live-session) PATH_TO_MZKPI PATH_TO_MZK")
    pi, mzk = [str(Path(path).resolve(strict=True)) for path in sys.argv[2:]]
    with tempfile.TemporaryDirectory() as folder:
        env = dict(os.environ, MZKPI_MZK=mzk, MZK_MPV="missing", LOCALAPPDATA=folder,
                   XDG_CONFIG_HOME=folder, XDG_RUNTIME_DIR=folder)
        env.pop("JAMENDO_CLIENT_ID", None)
        child = env.copy()
        child.pop("OPENAI_API_KEY", None)
        if "MZKPI_CONFIG" in env:
            config = json.loads(Path(env["MZKPI_CONFIG"]).read_text(encoding="utf8"))
            child.pop(config.get("key_env", ""), None)
        music = Path(folder, "fixtures")
        music.mkdir()
        for name in ("春 - 月", "夏 - 钢琴曲 piano", "秋 - 爵士乐 jazz"):
            (music / (name + ".wav")).touch()
        subprocess.run([mzk, "library", "add", music], env=child, check=True)
        passed = 0
        cases = CASES
        if session:
            from live_terminal import drive
            cases = [*CASES[:3], CASES[-1]]
            lines = drive([pi, "--json", "--dry-run"], [q for q, _ in cases], env)
            assert len(lines) == len(cases)
        for i, (prompt, expected) in enumerate(cases, 1):
            command = [pi, "--json", "--dry-run", "-p", prompt]
            if session:
                item = json.loads(lines[i - 1])
            else:
                response = subprocess.run(command, env=env, capture_output=True, timeout=240)
                item = json.loads(response.stdout)
                assert item["ok"] == (response.returncode == 0)
            result = item.get("result", {})
            actual = result.get("strategy", result.get("state"))
            if result.get("source") == "local_status_fallback":
                print(i, "local read fallback, excluded from model hits")
            ok = item["ok"] and actual == expected and "source" not in result
            if expected != "stopped":
                ok = ok and result.get("total") == 1
            print(i, expected, "pass" if ok else "miss", flush=True)
            passed += int(ok)
        assert subprocess.check_output([mzk, "player", "status"], env=child).strip() == b"stopped"
        print(f"{passed}/{len(cases)}")
        return int(passed != len(cases))


if __name__ == "__main__":
    sys.exit(main())
