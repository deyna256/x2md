import gc
import unittest
import weakref
from io import BytesIO
from pathlib import Path
from tempfile import TemporaryDirectory
from zipfile import ZipFile

import x2md
from x2md import ConversionError, FileFormat, Language, Ocr, OcrMode, Source


def package(parts):
    data = BytesIO()
    with ZipFile(data, "w") as archive:
        for name, body in parts.items():
            archive.writestr(name, body)
    return data.getvalue()


W = "http://schemas.openxmlformats.org/wordprocessingml/2006/main"
R = "http://schemas.openxmlformats.org/officeDocument/2006/relationships"
A = "http://schemas.openxmlformats.org/drawingml/2006/main"
PNG = b"\x89PNG\r\n\x1a\nimage bytes"


def docx(body, **parts):
    xml = (
        f'<w:document xmlns:w="{W}" xmlns:a="{A}" xmlns:r="{R}">'
        f"<w:body>{body}</w:body></w:document>"
    )
    return package({"word/document.xml": xml, **parts})


class ConversionTests(unittest.TestCase):
    def test_formats_match_the_core_and_reach_its_handlers(self):
        self.assertCountEqual([fmt.value for fmt in FileFormat], x2md._native.SUPPORTED_FORMATS)
        for fmt in FileFormat:
            with self.subTest(format=fmt):
                try:
                    document = x2md.convert(b"", fmt, Ocr(OcrMode.Off))
                except ConversionError as error:
                    self.assertNotEqual(error.kind, "UnsupportedFormat")
                else:
                    self.assertEqual(document.report.source_format, fmt)

    def test_pptx_converts_through_the_public_api(self):
        p = "http://schemas.openxmlformats.org/presentationml/2006/main"
        rel = "http://schemas.openxmlformats.org/package/2006/relationships"
        data = package(
            {
                "_rels/.rels": (
                    f'<Relationships xmlns="{rel}"><Relationship Id="main" '
                    f'Type="{R}/officeDocument" Target="ppt/presentation.xml"/></Relationships>'
                ),
                "ppt/presentation.xml": (
                    f'<p:presentation xmlns:p="{p}" xmlns:r="{R}">'
                    '<p:sldIdLst><p:sldId id="256" r:id="slide"/></p:sldIdLst></p:presentation>'
                ),
                "ppt/_rels/presentation.xml.rels": (
                    f'<Relationships xmlns="{rel}"><Relationship Id="slide" '
                    f'Type="{R}/slide" Target="slides/slide1.xml"/></Relationships>'
                ),
                "ppt/slides/slide1.xml": (
                    f'<p:sld xmlns:p="{p}" xmlns:a="{A}"><p:cSld><p:spTree>'
                    "<p:sp><p:txBody><a:p><a:r><a:t>Привет</a:t></a:r></a:p></p:txBody></p:sp>"
                    "</p:spTree></p:cSld></p:sld>"
                ),
            }
        )
        document = x2md.convert(data, FileFormat.Pptx)
        self.assertEqual(document.markdown.strip(), "Привет")
        self.assertEqual(document.report.source_format, FileFormat.Pptx)
        chunks = list(x2md.iter_markdown(data, FileFormat.Pptx))
        self.assertEqual("".join(chunk.markdown for chunk in chunks), document.markdown)

    def test_sources_results_and_ocr(self):
        data = "<h1>Привет</h1>".encode()
        reader = BytesIO(b"x" + data)
        reader.seek(1)
        with TemporaryDirectory() as directory:
            path = Path(directory) / "page"
            path.write_bytes(data)
            sources = [
                data,
                Source.Bytes(data),
                reader,
                Source.Reader(BytesIO(data)),
                path,
                str(path),
                Source.Path(path),
            ]
            for source in sources:
                with self.subTest(source=source):
                    doc = x2md.convert(
                        source, FileFormat.Html, Ocr(OcrMode.Off, [Language.Russian])
                    )
                    self.assertIsInstance(doc, x2md.MarkdownDocument)
                    self.assertEqual(doc.markdown.strip(), "# Привет")
                    self.assertEqual(doc.report.source_format, FileFormat.Html)
                    self.assertTrue(doc.report.backends)
                    self.assertEqual(doc.report.warnings, [])

    def test_chunk_and_report_include_warning(self):
        data = docx("<w:p><w:hyperlink><w:r><w:t>Link</w:t></w:r></w:hyperlink></w:p>")
        doc = x2md.convert(data, FileFormat.Docx)
        (chunk,) = x2md.iter_markdown(data, FileFormat.Docx)
        self.assertIsInstance(chunk, x2md.MarkdownChunk)
        self.assertEqual(chunk.markdown, doc.markdown)
        self.assertEqual(chunk.backends, doc.report.backends)
        self.assertEqual(chunk.warnings, doc.report.warnings)
        (warning,) = chunk.warnings
        self.assertEqual(warning.code, "docx_skipped_link")
        self.assertTrue(warning.message)
        self.assertIsNone(warning.page)

    def test_lazy_reader_and_late_write_error(self):
        class Reader(BytesIO):
            def read(self, size=-1):
                return super().read(8 if size is None or size < 0 else min(size, 8))

        source = Reader(b"x" * 90000)
        chunks = x2md.iter_markdown(source, FileFormat.Txt)
        self.assertEqual(source.tell(), 0)
        self.assertEqual(next(chunks).markdown, "xxxxxxxx")
        self.assertLess(source.tell(), 90000)
        pos = source.tell()
        del chunks
        self.assertEqual(source.tell(), pos)

        class Writer(BytesIO):
            def write(self, data):
                if self.tell() >= 3:
                    raise BrokenPipeError("closed")
                return super().write(data[:3])

        dest = Writer()
        with self.assertRaises(ConversionError) as err:
            x2md.convert_to(b"abcdef", FileFormat.Txt, Ocr(), dest)
        self.assertEqual(err.exception.kind, "Write")
        self.assertEqual(dest.getvalue(), b"abc")

    def test_batch_stops_after_error(self):
        def inputs():
            yield b"ok", FileFormat.Txt
            yield b"bad", FileFormat.Docx
            self.fail("requested input after conversion error")

        docs = x2md.convert_many(inputs())
        self.assertEqual(next(docs).markdown, "ok")
        with self.assertRaises(ConversionError) as err:
            next(docs)
        self.assertEqual(err.exception.kind, "InvalidDocument")
        self.assertEqual(list(docs), [])

    def test_writer_report_and_unsupported_ocr(self):
        dest = BytesIO()
        report = x2md.convert_to(b"a,b\n1,2\n", FileFormat.Csv, Ocr(), dest)
        chunks = list(x2md.iter_markdown(b"a,b\n1,2\n", FileFormat.Csv))
        self.assertEqual(len(chunks), 2)
        self.assertEqual(dest.getvalue().decode(), "".join(c.markdown for c in chunks))
        self.assertEqual(report.source_format, FileFormat.Csv)
        with self.assertRaises(ConversionError) as err:
            x2md.convert("missing", FileFormat.Txt, Ocr(OcrMode.Force))
        self.assertEqual(err.exception.kind, "UnsupportedOcrMode")
        self.assertEqual(err.exception.format, FileFormat.Txt)
        self.assertEqual(err.exception.mode, OcrMode.Force)

    def test_image_callbacks(self):
        word = docx(
            '<w:p><w:r><w:drawing><a:blip r:embed="img"/></w:drawing></w:r></w:p>',
            **{
                "word/_rels/document.xml.rels": (
                    '<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">'
                    f'<Relationship Id="img" Type="{R}/image" Target="media/p.png"/>'
                    "</Relationships>"
                ),
                "word/media/p.png": PNG,
            },
        )
        ns = "urn:oasis:names:tc:opendocument:xmlns:"
        writer = package(
            {
                "mimetype": "application/vnd.oasis.opendocument.text",
                "content.xml": (
                    f'<office:document-content xmlns:office="{ns}office:1.0" '
                    f'xmlns:text="{ns}text:1.0" '
                    f'xmlns:draw="{ns}drawing:1.0" xmlns:xlink="http://www.w3.org/1999/xlink">'
                    "<office:body><office:text><text:p><draw:frame>"
                    '<draw:image xlink:href="Pictures/p.png"/>'
                    "</draw:frame></text:p></office:text></office:body></office:document-content>"
                ),
                "Pictures/p.png": PNG,
            }
        )
        for fn, data, fmt in (
            (x2md.convert_docx_to_with_images, word, FileFormat.Docx),
            (x2md.convert_odt_to_with_images, writer, FileFormat.Odt),
        ):
            with self.subTest(fmt=fmt):
                handles = []

                def save(name, image, handles=handles):
                    self.assertEqual(name, "image-001.png")
                    self.assertEqual(image.read(3) + image.read(), PNG)
                    handles.append(image)
                    return "images/p.png"

                dest = BytesIO()
                self.assertEqual(fn(data, Ocr(), dest, save).source_format, fmt)
                self.assertIn(b"images/p.png", dest.getvalue())
                with self.assertRaises(ValueError):
                    handles[0].read()
                with self.assertRaises(ConversionError) as err:
                    fn(data, Ocr(), BytesIO(), lambda name, image: name)
                self.assertEqual(err.exception.kind, "Write")

                def cancel(name, image):
                    raise KeyboardInterrupt

                with self.assertRaises(KeyboardInterrupt):
                    fn(data, Ocr(), BytesIO(), cancel)

    def test_input_cycles_are_collectable(self):
        class Reader(BytesIO):
            chunks = None

        class Data(bytes):
            chunks = None
            reader = None

        for factory in (Reader, Data):
            source = factory(b"text")
            marker = Reader()
            if isinstance(source, Data):
                source.reader = marker
            else:
                marker = source
            ref = weakref.ref(marker)
            source.chunks = x2md.iter_markdown(source, FileFormat.Txt)
            del source, marker
            gc.collect()
            self.assertIsNone(ref(), factory.__name__)

    def test_control_flow_exceptions_escape(self):
        class Reader:
            def read(self, size):
                raise KeyboardInterrupt

        class Writer:
            def write(self, data):
                raise SystemExit(2)

        with self.assertRaises(KeyboardInterrupt):
            x2md.convert(Reader(), FileFormat.Txt)
        with self.assertRaises(SystemExit):
            x2md.convert_to(b"data", FileFormat.Txt, Ocr(), Writer())

    def test_short_writes_copy_linear_total(self):
        class Writer(BytesIO):
            offered = 0

            def write(self, data):
                self.offered += len(data)
                return super().write(data[:64])

        data = b"text" * 16384
        output = Writer()
        x2md.convert_to(data, FileFormat.Txt, Ocr(), output)
        self.assertEqual(output.getvalue(), data)
        self.assertLessEqual(output.offered, 2 * len(data))
