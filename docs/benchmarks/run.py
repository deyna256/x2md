"""Measure local PDF converters. See README.md for the required tools."""
import csv
import hashlib
import json
import os
from pathlib import Path
import random
import subprocess
import sys
import time


def run(destination, sources):
    worker = Path("target/release/examples/pdf_worker").resolve(strict=True)
    jar = Path(os.environ["OPENDATALOADER_JAR"]).resolve(strict=True)
    config = json.dumps({"ocr": {
        "backend": "tesseract", "language": ["rus", "eng"],
        "tessdata_path": os.environ["TESSDATA_PREFIX"],
        "tesseract_config": {"use_cache": False},
    }})
    destination.mkdir(parents=True, exist_ok=False)
    with (destination / "runs.csv").open("w", newline="") as data:
        writer = csv.writer(data)
        writer.writerow(["input", "engine", "seconds", "exit_code", "output_bytes"])
        for source in sources:
            key = hashlib.sha256(source.read_bytes()).hexdigest()
            commands = {
                "x2md": [worker, source, "rus", "eng"],
                "MarkItDown": ["markitdown", source],
                "Xberg": ["xberg", "extract", "--no-config-discovery", "--no-cache", "true",
                          "--content-format", "markdown", "--config-json", config, source],
                "OpenDataLoader": ["java", "-XX:ActiveProcessorCount=1", "-jar", jar,
                                   "--format", "markdown", "--image-output", "off"],
            }
            order = list(commands)
            random.Random(key).shuffle(order)
            for engine in order:
                folder = destination / key / engine
                folder.mkdir(parents=True)
                markdown = folder / (source.stem + ".md")
                command = commands[engine]
                stdout = markdown
                if engine == "OpenDataLoader":
                    command += ["--output-dir", folder, source]
                    stdout = folder / "stdout.log"
                elif engine == "Xberg":
                    command += ["-o", markdown]
                    stdout = folder / "stdout.log"
                with stdout.open("wb") as out, (folder / "stderr.log").open("wb") as log:
                    start = time.perf_counter()
                    result = subprocess.run(command, stdout=out, stderr=log)
                    seconds = time.perf_counter() - start
                size = markdown.stat().st_size if markdown.exists() else ""
                writer.writerow([key, engine, f"{seconds:.6f}", result.returncode, size])
                data.flush()


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit("Usage: python run.py NEW_OUTPUT_DIRECTORY FILE.pdf [FILE.pdf ...]")
    run(Path(sys.argv[1]).resolve(), [Path(arg).resolve(strict=True) for arg in sys.argv[2:]])
