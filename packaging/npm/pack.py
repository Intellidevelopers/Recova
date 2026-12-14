"""Package the three checksummed CI binaries without rebuilding them."""
from pathlib import Path
import hashlib
import io
import json
import tarfile

root = Path(__file__).resolve().parents[2]
source = root / "packaging/npm"
dist = root / "dist"
manifest = (source / "package.json").read_bytes()
version = json.loads(manifest)["version"]

def add(archive, name, data, mode=0o644):
    info = tarfile.TarInfo("package/" + name)
    info.size = len(data)
    info.mode = mode
    archive.addfile(info, io.BytesIO(data))

with tarfile.open(dist / f"recova-{version}.tgz", "w:gz", format=tarfile.USTAR_FORMAT) as out:
    add(out, "package.json", manifest)
    add(out, "bin/recova.cjs", (source / "bin/recova.cjs").read_bytes().replace(b"\r\n", b"\n"), 0o755)
    for name in ["README.md", "LICENSE", "docs/user-guide.md"]:
        add(out, name, (root / name).read_bytes())
    for platform, target in [("Windows-X64", "win32-x64"), ("Linux-X64", "linux-x64"), ("macOS-ARM64", "darwin-arm64")]:
        path = dist / f"recova-{platform}.tar.gz"
        expected = Path(str(path) + ".sha256").read_text().split()[0]
        if hashlib.sha256(path.read_bytes()).hexdigest() != expected:
            raise ValueError(f"Checksum mismatch for {path.name}")
        name = "recova.exe" if target == "win32-x64" else "recova"
        with tarfile.open(path, "r:gz") as bundle:
            member = bundle.getmember(name)
            if not member.isfile():
                raise ValueError(f"Missing regular executable in {path.name}")
            add(out, f"native/{target}/{name}", bundle.extractfile(member).read(), 0o755)
