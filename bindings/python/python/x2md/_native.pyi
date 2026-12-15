from collections.abc import Iterator

from . import FileFormat, OcrMode, _SaveImage, _Writer

Job = tuple[str, object, str, str, list[str]]
Warning = tuple[str, str, int | None]
Report = tuple[str, list[str], list[Warning]]
Chunk = tuple[str, int | None, list[str], list[Warning]]
SUPPORTED_FORMATS: list[str]

class ConversionError(Exception):
    kind: str
    reason: str
    format: FileFormat
    mode: OcrMode
    component: str
    found: int
    supported: int

def convert(args: Job) -> tuple[str, Report]: ...
def convert_to(args: Job, output: _Writer) -> Report: ...
def iter_markdown(args: Job) -> Iterator[Chunk]: ...
def with_images(args: Job, output: _Writer, callback: _SaveImage) -> Report: ...
