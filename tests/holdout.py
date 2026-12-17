"""Frozen holdout for opt-in local model evaluation, no player or online source."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

from live_terminal import drive

CASES = [
    ("请为我点播《竹影》", "竹影"),
    ('Play "Ember Tide" please', "ember tide"),
    ("换成《竹影》吧", "竹影"),
    ("I'd like the track titled Ember Tide.", "ember tide"),
    ("先别给我放《竹影》", None),
    ("No music right now, including Ember Tide.", None),
    ("《竹影》和《Ember Tide》哪个更短？", None),
    ("Is Ember Tide in my collection?", None),
]


def main(pi, mzk, titles=("竹影", "Ember Tide", "Ember")):
    with tempfile.TemporaryDirectory() as root:
        env = dict(os.environ, LOCALAPPDATA=root, XDG_CONFIG_HOME=root,
                   XDG_RUNTIME_DIR=root, MZKPI_MZK=mzk, MZK_MPV="missing")
        env.pop("JAMENDO_CLIENT_ID", None)
        folder = Path(root, "library")
        folder.mkdir()
        for title in titles:
            (folder / f"Test - {title}.wav").touch()
        child = env.copy()
        child.pop("OPENAI_API_KEY", None)
        if "MZKPI_CONFIG" in env:
            cfg = json.loads(Path(env["MZKPI_CONFIG"]).read_text(encoding="utf8"))
            child.pop(cfg.get("key_env", ""), None)
        subprocess.run([mzk, "library", "add", folder], env=child, check=True)
        lines = drive([pi, "--json", "--dry-run"], [q for q, _ in CASES], env)
        assert len(lines) == len(CASES)
        exact = withheld = 0
        for line, (_, title) in zip(lines, CASES):
            item = json.loads(line)
            result = item.get("result", {})
            if title:
                exact += int(item["ok"] and result.get("strategy") == "direct"
                             and result.get("total") == 1
                             and result.get("query", "").lower() == title)
            else:
                withheld += int(not item["ok"] or "count" in result
                                or result.get("state") == "stopped")
        print(f"exact {exact}/4, no playback plan (including errors) {withheld}/4")
        return int(exact + withheld != len(CASES))


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
