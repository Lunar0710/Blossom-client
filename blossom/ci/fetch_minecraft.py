"""Minecraft's own files from Mojang for a build machine, checked by their SHA-1: fetch_minecraft.py FOLDER.

They stay on that machine; nothing of them is uploaded or put into the build."""
import concurrent.futures
import hashlib
import json
import os
import sys
import time
import urllib.request
from pathlib import Path

lock = json.load(open("research-lock.json", encoding="utf8"))["minecraft"]
root = Path(sys.argv[1])
SYSTEM = {"win32": "windows", "darwin": "osx"}.get(sys.platform, "linux")


def get(url, path, sha1):
    path = root / path
    if path.exists():
        return
    for attempt in range(5):
        try:
            data = urllib.request.urlopen(url, timeout=60).read()
            if hashlib.sha1(data).hexdigest() != sha1:
                raise OSError(f"wrong bytes from {url}")
            path.parent.mkdir(parents=True, exist_ok=True)
            part = path.with_name(f"{path.name}.{os.getpid()}.part")
            part.write_bytes(data)
            part.replace(path)
            return
        except OSError:
            if attempt == 4:
                raise
            time.sleep(2 * (attempt + 1))


def allowed(library):
    result = "rules" not in library
    for rule in library.get("rules", []):
        if rule.get("os", {}).get("name", SYSTEM) == SYSTEM:
            result = rule["action"] == "allow"
    return result


sha1 = lock["manifest_sha1"]
get(f"https://piston-meta.mojang.com/v1/packages/{sha1}/{lock['version']}.json", "version.json", sha1)
version = json.loads((root / "version.json").read_bytes())
index = version["assetIndex"]
get(index["url"], f"assets/indexes/{index['id']}.json", index["sha1"])
objects = json.loads((root / f"assets/indexes/{index['id']}.json").read_bytes())["objects"]
jobs = [(version["downloads"][side]["url"], f"{side}.jar", version["downloads"][side]["sha1"]) for side in ("client", "server")]
for library in filter(allowed, version["libraries"]):
    artifact = library.get("downloads", {}).get("artifact")
    if artifact:
        jobs.append((artifact["url"], f"libraries/{artifact['path']}", artifact["sha1"]))
for h in {o["hash"] for o in objects.values()}:
    jobs.append((f"https://resources.download.minecraft.net/{h[:2]}/{h}", f"assets/objects/{h[:2]}/{h}", h))
with concurrent.futures.ThreadPoolExecutor(32) as pool:
    for done in concurrent.futures.as_completed([pool.submit(get, *job) for job in jobs]):
        done.result()
print(len(jobs), "files of Minecraft", version["id"])
