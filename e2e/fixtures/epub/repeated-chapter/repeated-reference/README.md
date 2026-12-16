# Repeated spine reference: intentionally invalid edge case

This derivative of the adjacent fictional EPUB repeats the first manifest
item at the end of the spine. It tests the documented repeated-read behavior
of x2md. EPUBCheck rejects it with RSC-005 (duplicate itemref), so this is
an intentionally nonconforming input, not a valid distributable EPUB. The
regular `../input.epub` is the valid book. Released under MIT OR Apache-2.0.
