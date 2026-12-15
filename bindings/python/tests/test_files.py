from pathlib import Path
from unittest import TestCase

from x2md import FileFormat, Ocr, OcrMode, convert, iter_markdown

ROOT = Path(__file__).resolve().parents[3]


class FileTests(TestCase):
    def test_native_pdf_uses_shared_fixture(self):
        path = ROOT / "tests/fixtures/pdf/illustrated-table.pdf"
        document = convert(path, FileFormat.Pdf, Ocr(OcrMode.Off))
        self.assertIn("# Quarterly report", document.markdown)
        self.assertIn("Kazan 730", document.markdown)
        self.assertEqual(document.report.backends, ["pdf_oxide"])
        chunks = iter_markdown(path, FileFormat.Pdf, Ocr(OcrMode.Off))
        self.assertEqual("".join(chunk.markdown for chunk in chunks), document.markdown)

    def test_native_djvu_uses_shared_fixture(self):
        path = ROOT / "tests/fixtures/djvu/indirect/last.djvu"
        self.assertEqual(
            convert(path, FileFormat.Djvu, Ocr(OcrMode.Off)).markdown,
            "Последняя страница.",
        )

    def test_prepared_documents_match_reviewed_markdown(self):
        formats: dict[str, FileFormat] = {fmt.value.lower(): fmt for fmt in FileFormat}
        cases = sorted(path for path in (ROOT / "e2e/fixtures").glob("*/*") if path.is_dir())
        if not cases:
            self.skipTest("reviewed golden cases are tracked in issues #45-55")
        for case in cases:
            with self.subTest(case=str(case)):
                inputs = list(case.glob("input.*"))
                self.assertEqual(len(inputs), 1, "each golden case needs one input file")
                fmt = formats[case.parent.name]
                document = convert(inputs[0], fmt, Ocr(OcrMode.Off))
                self.assertEqual(
                    document.markdown.encode("utf-8"), (case / "expected.md").read_bytes()
                )
