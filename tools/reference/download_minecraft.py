#!/usr/bin/env python3
"""Download official Minecraft Java reference files to a local/CI-only directory.
Nothing downloaded by this script is intended to be committed or redistributed.
"""
from __future__ import annotations
import argparse
import concurrent.futures
import hashlib
import json
import pathlib
import urllib.request

MANIFEST_URL = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json"
VERSION = "26.3"


def fetch(url: str, destination: pathlib.Path, expected_sha1: str | None = None) -> None:
    destination.parent.mkdir(parents=True, exist_ok=True)
    if destination.exists() and expected_sha1:
        if hashlib.sha1(destination.read_bytes()).hexdigest() == expected_sha1:
            return
    tmp = destination.with_suffix(destination.suffix + ".part")
    request = urllib.request.Request(url, headers={"User-Agent": "mc-engine-reference-test/0.1"})
    with urllib.request.urlopen(request, timeout=60) as response, tmp.open("wb") as out:
        while chunk := response.read(1024 * 1024):
            out.write(chunk)
    if expected_sha1:
        actual = hashlib.sha1(tmp.read_bytes()).hexdigest()
        if actual != expected_sha1:
            tmp.unlink(missing_ok=True)
            raise RuntimeError(f"SHA1 mismatch for {url}: expected {expected_sha1}, got {actual}")
    tmp.replace(destination)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--version", default=VERSION)
    parser.add_argument("--out", default=".reference/minecraft")
    parser.add_argument("--assets", action="store_true", help="download all indexed asset objects")
    args = parser.parse_args()
    root = pathlib.Path(args.out).resolve() / args.version
n    root.mkdir(parents=True, exist_ok=True)
    manifest_path = root / "version_manifest.json"
    fetch(MANIFEST_URL, manifest_path)
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    entry = next((v for v in manifest["versions"] if v["id"] == args.version), None)
    if not entry:
        raise SystemExit(f"Version {args.version} not found in official manifest")
    version_json_path = root / f"{args.version}.json"
    fetch(entry["url"], version_json_path, entry.get("sha1"))
    metadata = json.loads(version_json_path.read_text(encoding="utf-8"))
    client = metadata["downloads"]["client"]
    fetch(client["url"], root / "client.jar", client.get("sha1"))
    print(f"Verified Minecraft {args.version} client JAR ({client.get('size')} bytes)")
    asset_index = metadata["assetIndex"]
    index_path = root / "assets" / "indexes" / f"{asset_index['id']}.json"
    fetch(asset_index["url"], index_path, asset_index.get("sha1"))
    print(f"Verified asset index {asset_index['id']}")
    if args.assets:
        objects = json.loads(index_path.read_text(encoding="utf-8"))["objects"]
        def one(item: tuple[str, dict]) -> None:
            name, obj = item
            digest = obj["hash"]
            url = f"https://resources.download.minecraft.net/{digest[:2]}/{digest}"
            fetch(url, root / "assets" / "objects" / digest[:2] / digest, digest)
        with concurrent.futures.ThreadPoolExecutor(max_workers=12) as pool:
            list(pool.map(one, objects.items()))
        print(f"Downloaded and SHA1-verified {len(objects)} asset objects")
    print(f"Reference files stored locally at: {root}")

if __name__ == "__main__":
    main()
