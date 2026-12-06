"""Packs a launcher build for the mod manager.

    python tools/make-release.py --exe <path to the built launcher exe> --version 0.3.0 --out <folder>

Writes into <folder>:
  bbc-launcher-<version>.zip   bin/<exe name> + the --runtime files under bin/ (what the manager puts into the
                               player's launcher folder: shader-replace, D3D12, C++ runtime)
  catalog.json                 manager/catalog.json with this version, the zip's and the exe's sha256

and copies catalog.json over manager/catalog.json, so the next manager build knows this release even
offline. Upload both files (and the manager's exe) to the GitHub release.
"""

import argparse
import hashlib
import json
import pathlib
import zipfile

HERE = pathlib.Path(__file__).resolve().parent.parent


def sha256(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--exe", required=True, type=pathlib.Path)
    ap.add_argument("--version", required=True)
    ap.add_argument("--base", default=None, help="launcher version the build is made from, e.g. v1.1.12")
    ap.add_argument("--out", required=True, type=pathlib.Path)
    ap.add_argument("--runtime", type=pathlib.Path, default=None, help="folder whose files go into bin/ beside the exe")
    a = ap.parse_args()

    a.out.mkdir(parents=True, exist_ok=True)
    name = f"bbc-launcher-{a.version}.zip"
    zpath = a.out / name
    info = zipfile.ZipInfo(f"bin/{a.exe.name}", date_time=(2026, 1, 1, 0, 0, 0))
    info.compress_type = zipfile.ZIP_DEFLATED
    with zipfile.ZipFile(zpath, "w") as z:
        z.writestr(info, a.exe.read_bytes(), compresslevel=9)
        if a.runtime:
            for f in sorted(a.runtime.rglob("*")):
                if f.is_file():
                    ri = zipfile.ZipInfo("bin/" + f.relative_to(a.runtime).as_posix(), date_time=(2026, 1, 1, 0, 0, 0))
                    ri.compress_type = zipfile.ZIP_DEFLATED
                    z.writestr(ri, f.read_bytes(), compresslevel=9)

    cat_path = HERE / "manager" / "catalog.json"
    cat = json.loads(cat_path.read_text(encoding="utf-8"))
    old = cat.get("package")
    if old and cat.get("version") != a.version:
        prev = [p for p in cat.get("previous", []) if p["exe_sha256"] != old["exe_sha256"]]
        cat["previous"] = [{"version": cat["version"], "exe_sha256": old["exe_sha256"]}] + prev
    cat["version"] = a.version
    if a.base:
        cat["base"] = a.base
    cat["package"] = {
        "file": name,
        "sha256": sha256(zpath),
        "size": zpath.stat().st_size,
        "exe_sha256": sha256(a.exe),
    }
    text = json.dumps(cat, indent=2, ensure_ascii=False) + "\n"
    (a.out / "catalog.json").write_text(text, encoding="utf-8")
    cat_path.write_text(text, encoding="utf-8")
    print(f"{zpath}  {cat['package']['size']} bytes  sha256 {cat['package']['sha256']}")
    print(f"exe sha256 {cat['package']['exe_sha256']}")


if __name__ == "__main__":
    main()
