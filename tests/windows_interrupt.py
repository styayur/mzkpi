"""Run a Ctrl+C check in a private Windows console with a stalled loopback model."""
import ctypes
import json
import os
from pathlib import Path
import signal
import socket
import subprocess
import sys
import tempfile


def check():
    # Git Bash can pass an inherited ignore-Ctrl+C flag to native children.
    # Clear it inside our private console before starting the CLI.
    assert ctypes.windll.kernel32.SetConsoleCtrlHandler(None, False)
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    with tempfile.TemporaryDirectory() as tmp, socket.socket() as listener:
        listener.bind(("127.0.0.1", 0))
        listener.settimeout(20)
        listener.listen()
        cfg = Path(tmp, "config.json")
        cfg.write_text(json.dumps({
            "base_url": f"http://127.0.0.1:{listener.getsockname()[1]}/v1",
            "key_env": "",
        }))
        with subprocess.Popen(
            [sys.argv[1], "--json", "-p", "Play the song titled Moon"], stdout=subprocess.PIPE,
            env=dict(os.environ, MZKPI_MZK=sys.argv[2], MZKPI_CONFIG=str(cfg)),
        ) as child:
            try:
                conn, _ = listener.accept()
                with conn:
                    conn.settimeout(10)
                    assert conn.recv(1024)
                    assert ctypes.windll.kernel32.GenerateConsoleCtrlEvent(0, 0)
                    result = child.communicate(timeout=8)[0]
                    assert child.returncode == 130 and json.loads(result)["error"] == "interrupted"
            finally:
                if child.poll() is None:
                    child.terminate()


if __name__ == "__main__":
    if len(sys.argv) == 3:
        info = subprocess.STARTUPINFO()
        info.dwFlags = subprocess.STARTF_USESHOWWINDOW
        info.wShowWindow = 0
        subprocess.run([sys.executable, *sys.argv, "isolated"], check=True, stderr=sys.stderr,
                       creationflags=subprocess.CREATE_NEW_CONSOLE, startupinfo=info, timeout=45)
    else:
        check()
