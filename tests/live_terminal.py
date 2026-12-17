"""Opt-in real model session. Feed a dedicated terminal, never the user's console."""
import os
import subprocess
import sys


def drive(command, prompts, env):
    data = "\n".join([*prompts, "/exit", ""])
    if os.name == "nt":
        # The worker owns its console. Do not attach to another session.
        info = subprocess.STARTUPINFO()
        info.dwFlags = subprocess.STARTF_USESHOWWINDOW
        result = subprocess.run(
            [sys.executable, __file__, *command], env=env, input=data.encode(),
            capture_output=True, check=True, timeout=990, startupinfo=info,
            creationflags=subprocess.CREATE_NEW_CONSOLE,
        )
        return result.stdout.splitlines()
    import pty
    master, slave = pty.openpty()
    try:
        with subprocess.Popen(command, stdin=slave, stdout=subprocess.PIPE,
                              stderr=subprocess.DEVNULL, env=env) as child:
            try:
                os.write(master, data.encode())
                output = child.communicate(timeout=980)[0]
                assert child.returncode == 0
                return output.splitlines()
            finally:
                if child.poll() is None:
                    child.kill()
    finally:
        os.close(master)
        os.close(slave)


def windows_worker():
    import ctypes
    import msvcrt
    import struct
    owners = (ctypes.c_ulong * 2)()
    count = ctypes.windll.kernel32.GetConsoleProcessList(owners, 2)
    if count != 1 or owners[0] != os.getpid():
        sys.exit("requires a private test console")
    data = sys.stdin.buffer.read().decode().replace("\n", "\r")
    with open("CONIN$", "rb", buffering=0) as console:
        handle = ctypes.c_void_p(msvcrt.get_osfhandle(console.fileno()))
        keys = b"".join(
            struct.pack("<HxxIHHHHI", 1, down, 1, 13 if ch == "\r" else 0, 0, ord(ch), 0)
            for ch in data for down in (1, 0)
        )
        sent = ctypes.c_uint()
        assert ctypes.windll.kernel32.WriteConsoleInputW(
            handle, keys, len(keys) // 20, ctypes.byref(sent)
        ) and sent.value == len(keys) // 20
        result = subprocess.run(sys.argv[1:], stdin=console, capture_output=True,
                                check=True, timeout=980)
        sys.stdout.buffer.write(result.stdout)


if __name__ == "__main__" and os.name == "nt":
    windows_worker()
