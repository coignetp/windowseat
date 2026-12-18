"""PNG and contact sheet utilities shared by the headless reviewers."""
import struct
import zlib

WIDTH, HEIGHT = 320, 180
COLUMNS, GAP = 4, 4
PNG_SIGNATURE = b"\x89PNG\r\n\x1a\n"


def read_frame(path, size=(WIDTH, HEIGHT)):
    """Decode 8-bit RGB rows written by Windowseat's PNG exporter."""
    width, height = size
    png = path.read_bytes()
    if not png.startswith(PNG_SIGNATURE):
        raise ValueError(f"{path}: expected a PNG")

    compressed = bytearray()
    position = len(PNG_SIGNATURE)
    while position < len(png):
        size, kind = struct.unpack_from(">I4s", png, position)
        payload = png[position + 8 : position + 8 + size]
        if kind == b"IHDR":
            if struct.unpack(">IIBBBBB", payload) != (width, height, 8, 2, 0, 0, 0):
                raise ValueError(f"{path}: unexpected PNG dimensions or format")
        elif kind == b"IDAT":
            compressed.extend(payload)
        elif kind == b"IEND":
            break
        position += size + 12

    row_bytes = width * 3
    rows = zlib.decompress(compressed)
    if len(rows) != height * (row_bytes + 1):
        raise ValueError(f"{path}: unexpected PNG scanline data")
    pixels = bytearray()
    for offset in range(0, len(rows), row_bytes + 1):
        row = bytearray(rows[offset + 1 : offset + row_bytes + 1])
        if rows[offset] == 1:  # PNG Sub filter used by Windowseat
            for index in range(3, row_bytes):
                row[index] = (row[index] + row[index - 3]) & 255
        elif rows[offset] != 0:
            raise ValueError(f"{path}: unsupported PNG row filter {rows[offset]}")
        pixels.extend(row)
    return pixels


def png_chunk(kind, payload):
    return (
        struct.pack(">I", len(payload))
        + kind
        + payload
        + struct.pack(">I", zlib.crc32(kind + payload))
    )


def write_sheet(path, frames):
    rows = (len(frames) + COLUMNS - 1) // COLUMNS
    width = COLUMNS * WIDTH + (COLUMNS + 1) * GAP
    height = rows * HEIGHT + (rows + 1) * GAP
    stride = width * 3 + 1
    scanlines = bytearray(stride * height)
    for index, frame in enumerate(frames):
        column = GAP + (index % COLUMNS) * (WIDTH + GAP)
        row = GAP + (index // COLUMNS) * (HEIGHT + GAP)
        for y in range(HEIGHT):
            offset = (row + y) * stride + 1 + column * 3
            scanlines[offset : offset + WIDTH * 3] = frame[
                y * WIDTH * 3 : (y + 1) * WIDTH * 3
            ]

    header = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    path.write_bytes(
        PNG_SIGNATURE
        + png_chunk(b"IHDR", header)
        + png_chunk(b"IDAT", zlib.compress(scanlines))
        + png_chunk(b"IEND", b"")
    )
