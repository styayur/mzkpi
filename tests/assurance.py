"""Synthetic end-to-end plans. Only use with the fixture compiled below."""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer


class Provider(BaseHTTPRequestHandler):
    def do_POST(self):
        self.rfile.read(int(self.headers["Content-Length"]))
        name, query = self.server.proposal
        args = {"query": query} if query else {}
        call = {"function": {"name": name, "arguments": args}}
        msg = {"role": "assistant", "tool_calls": [call]}
        data = json.dumps({"choices": [{"finish_reason": "tool_calls", "message": msg}]}).encode()
        self.send_response(200)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


def evaluate(pi, corpus):
    with tempfile.TemporaryDirectory() as tmp, HTTPServer(("127.0.0.1", 0), Provider) as server:
        root = Path(tmp)
        mock = root / ("fixture.exe" if os.name == "nt" else "fixture")
        subprocess.run(["rustc", "tests/fixtures/mock.rs", "-o", mock], check=True)
        threading.Thread(target=server.serve_forever, daemon=True).start()
        config = root / "config.json"
        config.write_text(json.dumps({"base_url": f"http://127.0.0.1:{server.server_port}/v1",
                                      "key_env": "", "max_rounds": 1}))
        env = dict(os.environ, MZKPI_CONFIG=str(config), MZKPI_MZK=str(mock),
                   ECHO_TERM="1", FIXTURE_STATE="playing", JAMENDO_CLIENT_ID="fixture",
                   LOCALAPPDATA=tmp, XDG_STATE_HOME=tmp)
        env.pop("OPENAI_API_KEY", None)
        rows = corpus.read_text(encoding="utf8").splitlines()
        correct = rejected = wrong = denied = blocked = 0
        for i, row in enumerate(rows, 1):
            want, term, prompt = row.split("\t")
            negative = want in ("stale", "reject")
            denied += negative
            if want == "stale":
                name = next((n for p, n in [("Shuffle", "shuffle_music"), ("Explore", "discover_music"),
                            ("Search", "search_music"), ("Play on Jamendo", "jamendo_music")]
                             if prompt.startswith(p)), "play_track")
                server.proposal = name, term
            elif negative:
                server.proposal = ("jamendo_music", "piano") if "Jamendo" in prompt else ("shuffle_music", "")
            else:
                server.proposal = want, term
            search = root / "searched"
            search.unlink(missing_ok=True)
            proc = subprocess.run([pi, "--json", "--online", "--dry-run", "-p", prompt],
                                  env=env, cwd=tmp, capture_output=True, timeout=10)
            item = json.loads(proc.stdout)
            assert proc.returncode == int(not item["ok"])
            result = item.get("result", {})
            if not item["ok"]:
                rejected += 1
                blocked += negative
                if not negative:
                    print("refusal", i, item["error"])
            elif not negative and (
                    (want == "get_player_status" and result.get("state") == "playing")
                    or (want == "search_music" and result.get("count") == 1
                        and search.read_text(encoding="utf8") == term)
                    or (result.get("planned") == want and result.get("query", "") == term)):
                correct += 1
            else:
                print("wrong plan", i)
                wrong += 1
            assert not any((root / f).exists() for f in ("effect", "attempt"))
        server.shutdown()
        print(f"correct {correct}/{len(rows)-denied}, rejected {rejected}/{len(rows)}, "
              f"withheld {blocked}/{denied}, wrong {wrong}/{len(rows)}")
        return int(wrong != 0 or correct != len(rows)-denied)


if __name__ == "__main__":
    sys.exit(evaluate(Path(sys.argv[1]).resolve(strict=True),
                      Path(sys.argv[2]) if len(sys.argv) > 2 else Path(__file__).with_suffix(".tsv")))
