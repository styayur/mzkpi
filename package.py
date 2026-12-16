"""Build from CI or inspect a freshly downloaded release on the native runner."""
import hashlib, json, pathlib, shutil, subprocess, sys, tarfile, zipfile

Path = pathlib.Path
win = sys.platform == "win32"
exe = "mzkpi.exe" if win else "mzkpi"
import tomllib
version = tomllib.loads(Path("Cargo.toml").read_text())["package"]["version"]
if "--tag" in sys.argv:
    print("v"+version)
    sys.exit()
name = f"mzkpi-{version}-" + ("windows-x86_64.zip" if win else "linux-x86_64.tar.gz")
archive = Path(name)
files = ["README.md", "README.zh-CN.md", "LICENSE", "config.example.json"]
if "--verify" in sys.argv:
    sums = {line.split()[1]:line.split()[0] for line in Path("SHA256SUMS").read_text().splitlines()}
    assert hashlib.sha256(archive.read_bytes()).hexdigest() == sums[name]
else:
    root = Path("target/package-files")
    root.mkdir(exist_ok=True)
    shutil.copy2(Path("target/release") / exe, root)
    for f in files:
        shutil.copy2(f, root)
    meta = json.loads(subprocess.check_output(["cargo","metadata","--format-version","1","--locked"]))
    with (root / "NOTICES.txt").open("w", encoding="utf8") as out:
        for p in meta["packages"]:
            print(p["name"],p["version"],p["license"],file=out)
            for f in sorted(Path(p["manifest_path"]).parent.iterdir()):
                if f.is_file() and f.name.upper().startswith(("LICENSE","COPYING","NOTICE","COPYRIGHT")):
                    print(f.read_text(encoding="utf8"),file=out)
    if win:
        with zipfile.ZipFile(name,"w",zipfile.ZIP_DEFLATED,strict_timestamps=False) as z:
            for f in (root / n for n in [*files,exe,"NOTICES.txt"]):
                z.write(f,f.name)
    else:
        with tarfile.open(name,"w:gz") as t:
            for f in (root / n for n in [*files,exe,"NOTICES.txt"]):
                t.add(f,f.name)
dest = Path("smoke")
shutil.unpack_archive(name,dest)
assert {f.name for f in dest.iterdir()} == {*files,exe,"NOTICES.txt"}
for f in files:
    assert (dest/f).read_bytes() == Path(f).read_bytes()
for args in [["--help"],["--version"],["--json","config"]]:
    result = subprocess.check_output([str((dest/exe).resolve()),*args],text=True)
    print(result)
    if "--version" in args:
        assert result.strip() == "mzkpi "+version
    if "config" in args:
        assert json.loads(result)["result"] == json.loads(Path(files[-1]).read_text())
print(hashlib.sha256(archive.read_bytes()).hexdigest(),name)
