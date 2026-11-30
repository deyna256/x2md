# PDF conversion benchmark

On 30 November 2026, four local converters processed the same 84 PDFs (1,522 pages). Each file started a fresh process. This measures a worker that handles individual jobs, including startup and writing Markdown to disk.

| Converter | Median time per PDF | Non-empty outputs | Word error, 67 chapters | Word error, 12 scans |
| --- | ---: | ---: | ---: | ---: |
| **x2md** | **0.256 s** | **84 / 84** | 20.75% | 7.90% |
| Xberg | 0.634 s | 84 / 84 | 19.56% | **6.52%** |
| MarkItDown | 1.320 s | 72 / 84 | 67.42% | 100% |
| OpenDataLoader | 2.360 s | 72 / 84 | **13.87%** | 100% |

All 336 processes exited successfully. MarkItDown and OpenDataLoader returned empty output for each of the 12 scans in their tested local configurations. OpenDataLoader had the lowest word error rate on the book chapters.

**Time** is the median over all 84 attempts. **Word error rate (WER)** is the total number of word insertions, deletions and substitutions divided by the total reference words in that group. A converter that returns empty text for a scan misses every reference word. WER measures text and reading order. It does not score Markdown headings, table structure, formulas or punctuation.

[Download all 336 measurements](results.csv) · [Chart](pdf-comparison.png)

## Inputs and settings

- **67 book chapters, 1,498 pages.** Economics, algorithms and medicine, paired with their DOCX sources. Some differences in wording, captions or headers between editions can count as errors.
- **12 one-page scans.** Ten rasterized book pages and two OCR controls with reference text. Scores are weighted by the number of words on each page.
- **5 public fixtures, 12 pages.** Every [PDF fixture in x2md](../../tests/fixtures/pdf), including a mixed document, an illustrated table, a tagged heading and a JPEG 2000 scan. These contribute to timing. The books and research scans are local inputs and are excluded from the repository.

| Converter | Measured configuration |
| --- | --- |
| [x2md 0.1.1](https://github.com/deyna256/x2md/commit/2cc70ee93ba943aa51af2dee6b99cf39b2e3a101) | Release build of the example PDF worker, automatic page routing, Russian and English Tesseract fast models. PDFium build 8125 available. |
| [Xberg CLI 1.5.4](https://github.com/xberg-io/xberg) | Markdown output, Tesseract with the same two languages and models, cache disabled. |
| [MarkItDown 0.1.9](https://github.com/microsoft/markitdown) | Local PDF converter with its default settings and plugins disabled. |
| [OpenDataLoader PDF 2.5.24](https://github.com/opendataloader-project/opendataloader-pdf) | Local Java CLI, image export disabled. The hybrid OCR service was off. |

Measured on Linux with an AMD Ryzen 5 5500U. Four queues ran on separate physical cores. Each input and all four of its conversions stayed on one core, with converter order shuffled deterministically by input hash. Each file/tool pair ran once. The OS file cache was shared. These numbers describe this corpus and setup. A long-lived process, different languages or another OCR configuration can give different results.

For scoring, we rendered Markdown with tables and inline HTML enabled, extracted visible text, applied Unicode NFKC and case folding, then compared sequences of words and numbers. The CSV includes edit counts and reference lengths so the group scores can be recomputed. Blank scoring fields identify the five public fixtures. Private filenames and document text are excluded.

## Repeat the public subset

Use Linux with the PDF tools in the [conversion guide](../conversion.md#pdf). Install the converter versions above, including PDF support for MarkItDown. Put `markitdown`, `xberg`, and `java` on your PATH. Set `OPENDATALOADER_JAR` to the CLI jar and `TESSDATA_PREFIX` to the directory containing the fast `rus` and `eng` language files.

From the repository root, choose an available CPU in place of `2` if needed and a fresh output directory.

```sh
cargo build --release --locked --example pdf_worker
export OMP_THREAD_LIMIT=1 OMP_NUM_THREADS=1 RAYON_NUM_THREADS=1
export OPENBLAS_NUM_THREADS=1 MKL_NUM_THREADS=1
taskset -c 2 python3 docs/benchmarks/run.py .local/benchmark-public tests/fixtures/pdf/*.pdf
```

The [runner](run.py) writes a CSV of timings, exit codes and output sizes, plus Markdown and diagnostic logs per input and converter. Compare these timings with the `fixture` rows in the published CSV. To regenerate the figure from the published measurements, run `uv run --no-project --with matplotlib python docs/benchmarks/plot.py`.
