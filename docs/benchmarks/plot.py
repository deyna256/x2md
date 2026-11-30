"""Render the README figure from results.csv with Matplotlib."""
import csv
from pathlib import Path
from statistics import median

import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle

folder = Path(__file__).resolve().parent
with (folder / "results.csv").open() as data:
    rows = list(csv.DictReader(data))
inputs = {row["input"] for row in rows}
scans_count = len({row["input"] for row in rows if row["group"] == "scan"})
metrics = []
for engine in sorted({row["engine"] for row in rows}):
    runs = [row for row in rows if row["engine"] == engine]
    if len(runs) != len(inputs) or {row["input"] for row in runs} != inputs:
        raise ValueError(f"{engine} must have one measurement per input")
    scans = [row for row in runs if row["group"] == "scan"]
    pages = sum(int(row["pages"]) for row in runs)
    seconds = median(float(row["seconds"]) for row in runs)
    words = sum(int(row["reference_words"]) for row in scans)
    error = 100 * sum(int(row["word_edits"]) for row in scans) / words
    metrics.append((seconds, engine, error))

ink, muted, accent = "#172442", "#475a73", "#403bc2"
paper, track = "#f5f8fd", "#dce4ed"
fig = plt.figure(figsize=(9.6, 3.95), facecolor=paper)
ax = fig.add_axes([0, 0, 1, 1], xlim=(0, 1), ylim=(0, 1))
ax.axis("off")


def label(x, y, value, size, color=ink, **kwargs):
    ax.text(x, y, value, fontsize=size, color=color, va="center", **kwargs)


label(.045, .88, "PDF to Markdown", 25, weight="bold")
label(.955, .88, f"{len(inputs)} PDFs  /  {pages:,} pages", 12, ha="right", color=muted)
ax.plot([.045, .955], [.775, .775], color=track, lw=1.2)
label(.045, .67, "Converter", 13, weight="bold")
label(.32, .67, "Time per file", 13, weight="bold")
label(.67, .67, "Word error on scans", 13, weight="bold")
label(.32, .609, f"Median over {len(inputs)} PDFs", 10, color=muted)
label(.67, .609, f"{scans_count} scans with reference text", 10, color=muted)
modes = {"x2md": "Automatic OCR", "Xberg": "Automatic OCR",
         "MarkItDown": "Local, no OCR", "OpenDataLoader": "Local, no OCR"}
for i, (seconds, engine, error) in enumerate(sorted(metrics)):
    y = .50 - i * .106
    color = accent if engine == "x2md" else muted
    if engine == "x2md":
        ax.add_patch(Rectangle((.025, y - .047), .95, .094, color="#e8e8fb", lw=0))
    label(.045, y + .014, engine, 13, color=color, weight="bold" if engine == "x2md" else "normal")
    label(.045, y - .025, modes[engine], 8, color=muted)
    for x, width, ratio, value in [
        (.32, .19, seconds / max(row[0] for row in metrics), f"{seconds:.2f} s"),
        (.67, .18, error / max(100, max(row[2] for row in metrics)), f"{error:.1f}%"),
    ]:
        ax.add_patch(Rectangle((x, y - .009), width, .018, color=track, lw=0))
        ax.add_patch(Rectangle((x, y - .009), width * ratio, .018, color=color, lw=0))
        label(x + width + .014, y, value, 12, color=color, family="DejaVu Sans Mono")
label(.045, .066, "Single-core workers  ·  Ryzen 5 5500U  ·  x2md 2cc70ee", 10, color=muted)
label(.955, .066, "Lower is better", 10, color=muted, ha="right")
fig.savefig(folder / "pdf-comparison.png", dpi=180)
