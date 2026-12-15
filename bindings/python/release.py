"""Validate tested distributions and remove identical files already on PyPI."""

import argparse
import hashlib
import json
import os
import tarfile
import tomllib
import urllib.error
import urllib.parse
import urllib.request
import zipfile
from email.parser import Parser
from pathlib import Path

from packaging.version import Version


def artifacts(directory: Path, rust_version: str) -> tuple[str, dict[str, Path]]:
    sources = list(directory.glob("*.tar.gz"))
    wheels = list(directory.glob("*.whl"))
    if len(sources) != 1 or len(wheels) != 3 or len(list(directory.iterdir())) != 4:
        raise ValueError("expected one source distribution and three platform wheels")
    source = sources[0]
    prefix = source.name.removesuffix(".tar.gz")
    with tarfile.open(source) as archive:
        manifest = archive.extractfile(f"{prefix}/Cargo.toml")
        metadata = archive.extractfile(f"{prefix}/PKG-INFO")
        if manifest is None or metadata is None:
            raise ValueError("source distribution is missing its manifest or metadata")
        if (
            tomllib.loads(manifest.read().decode())["workspace"]["package"]["version"]
            != rust_version
        ):
            raise ValueError("source distribution does not match the Rust release version")
        info = Parser().parsestr(metadata.read().decode())
    version = info["Version"]
    if info["Name"] != "x2md" or not version:
        raise ValueError("expected x2md source distribution metadata with a version")
    if Version(version) != Version(rust_version):
        raise ValueError("Python metadata does not match the Rust release version")
    for wheel in wheels:
        with zipfile.ZipFile(wheel) as archive:
            (name,) = (name for name in archive.namelist() if name.endswith(".dist-info/METADATA"))
            info = Parser().parsestr(archive.read(name).decode())
        if info["Name"] != "x2md" or info["Version"] != version:
            raise ValueError(f"{wheel.name} does not match the source distribution")
    return version, {path.name: path for path in [source, *wheels]}


def published_files(version: str) -> list[dict]:
    url = f"https://pypi.org/pypi/x2md/{urllib.parse.quote(version, safe='')}/json"
    try:
        with urllib.request.urlopen(url, timeout=30) as response:
            return json.load(response)["urls"]
    except urllib.error.HTTPError as error:
        if error.code == 404:
            return []
        raise


def remove_published(files: dict[str, Path], published: list[dict]) -> bool:
    for item in published:
        path = files.get(item["filename"])
        if (
            path is None
            or hashlib.sha256(path.read_bytes()).hexdigest() != item["digests"]["sha256"]
        ):
            raise ValueError(f"published file {item['filename']} differs from the tested artifacts")
    # Validate the whole release before removing any already uploaded files.
    for item in published:
        files[item["filename"]].unlink()
    return len(published) < len(files)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("rust_version")
    args = parser.parse_args()
    version, files = artifacts(args.directory, args.rust_version)
    pending = remove_published(files, published_files(version))
    if output := os.environ.get("GITHUB_OUTPUT"):
        with Path(output).open("a") as destination:
            destination.write(f"publish={str(pending).lower()}\n")
    print(f"x2md {version}: {'upload missing files' if pending else 'already published'}")


if __name__ == "__main__":
    main()
