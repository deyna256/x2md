"""Python bindings for the x2md Rust crate."""

from __future__ import annotations

from collections.abc import Callable, Iterable, Iterator, Sequence
from dataclasses import dataclass, field
from enum import Enum
from os import PathLike
from typing import Protocol

from . import _native
from ._native import ConversionError


class _Reader(Protocol):
    def read(self, size: int, /) -> bytes: ...


class _ImageReader(Protocol):
    def read(self, size: int = -1, /) -> bytes: ...


class _Writer(Protocol):
    def write(self, data: bytes, /) -> int: ...


class FileFormat(Enum):
    Markdown = "Markdown"
    Txt = "Txt"
    Docx = "Docx"
    Epub = "Epub"
    Pdf = "Pdf"
    Djvu = "Djvu"
    Csv = "Csv"
    Tsv = "Tsv"
    Html = "Html"
    Odt = "Odt"
    Pptx = "Pptx"


class Language(Enum):
    English = "English"
    Russian = "Russian"


class OcrMode(Enum):
    Off = "Off"
    Auto = "Auto"
    Force = "Force"

    @classmethod
    def default(cls) -> OcrMode:
        return cls.Auto


@dataclass(frozen=True)
class Ocr:
    mode: OcrMode = OcrMode.Auto
    languages: Sequence[Language] = ()

    @classmethod
    def default(cls) -> Ocr:
        return cls()


@dataclass(frozen=True)
class Source:
    kind: str
    value: str | PathLike[str] | bytes | _Reader

    @classmethod
    def Path(cls, path: str | PathLike[str]) -> Source:
        return cls("Path", path)

    @classmethod
    def Bytes(cls, data: bytes) -> Source:
        return cls("Bytes", data)

    @classmethod
    def Reader(cls, reader: _Reader) -> Source:
        return cls("Reader", reader)


_Input = Source | str | PathLike[str] | bytes | _Reader
_SaveImage = Callable[[str, _ImageReader], str]


@dataclass
class ConversionWarning:
    code: str
    message: str
    page: int | None


@dataclass
class MarkdownChunk:
    markdown: str = ""
    page: int | None = None
    backends: list[str] = field(default_factory=list)
    warnings: list[ConversionWarning] = field(default_factory=list)

    @classmethod
    def default(cls) -> MarkdownChunk:
        return cls()


@dataclass
class ConversionReport:
    source_format: FileFormat
    backends: list[str]
    warnings: list[ConversionWarning]


@dataclass
class MarkdownDocument:
    markdown: str
    report: ConversionReport


def _args(source: _Input, format: FileFormat, ocr: Ocr) -> _native.Job:
    if not isinstance(source, Source):
        if isinstance(source, bytes):
            source = Source.Bytes(source)
        elif isinstance(source, (str, PathLike)):
            source = Source.Path(source)
        else:
            source = Source.Reader(source)
    return (
        source.kind,
        source.value,
        format.value,
        ocr.mode.value,
        [language.value for language in ocr.languages],
    )


def _report(raw: _native.Report) -> ConversionReport:
    format, backends, warnings = raw
    return ConversionReport(FileFormat(format), backends, [ConversionWarning(*w) for w in warnings])


def _chunk(raw: _native.Chunk) -> MarkdownChunk:
    text, page, backends, warnings = raw
    return MarkdownChunk(text, page, backends, [ConversionWarning(*w) for w in warnings])


def iter_markdown(source: _Input, format: FileFormat, ocr: Ocr = Ocr()) -> Iterator[MarkdownChunk]:
    return map(_chunk, _native.iter_markdown(_args(source, format, ocr)))


def convert(source: _Input, format: FileFormat, ocr: Ocr = Ocr()) -> MarkdownDocument:
    markdown, report = _native.convert(_args(source, format, ocr))
    return MarkdownDocument(markdown, _report(report))


def convert_to(source: _Input, format: FileFormat, ocr: Ocr, output: _Writer) -> ConversionReport:
    return _report(_native.convert_to(_args(source, format, ocr), output))


def convert_many(
    inputs: Iterable[tuple[_Input, FileFormat]], ocr: Ocr = Ocr()
) -> Iterator[MarkdownDocument]:
    for source, format in inputs:
        yield convert(source, format, ocr)


def convert_docx_to_with_images(
    source: _Input, ocr: Ocr, output: _Writer, save_image: _SaveImage
) -> ConversionReport:
    return _report(_native.with_images(_args(source, FileFormat.Docx, ocr), output, save_image))


def convert_odt_to_with_images(
    source: _Input, ocr: Ocr, output: _Writer, save_image: _SaveImage
) -> ConversionReport:
    return _report(_native.with_images(_args(source, FileFormat.Odt, ocr), output, save_image))


__all__ = [
    "ConversionError",
    "ConversionReport",
    "ConversionWarning",
    "FileFormat",
    "Language",
    "MarkdownChunk",
    "MarkdownDocument",
    "Ocr",
    "OcrMode",
    "Source",
    "convert",
    "convert_docx_to_with_images",
    "convert_many",
    "convert_odt_to_with_images",
    "convert_to",
    "iter_markdown",
]
