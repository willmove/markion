"""Generate only synthetic files under a new directory."""

import argparse
import hashlib
import json
import struct
import zlib
from pathlib import Path


def png(edge):
    def chunk(tag, data):
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data))

    row = bytes([0]) + bytes([25, 97, 188]) * edge
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">2I5B", edge, edge, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(row * edge))
        + chunk(b"IEND", b"")
    )


def article(root):
    assets = root / "article.assets"
    assets.mkdir()
    (assets / "tile.png").write_bytes(png(96))
    text = """# Delivery · 交付核对

Check the draft before delivery. 请核对图片、脚注和公式。[^a]

![本地图片](article.assets/tile.png)

![缺失资源](missing.png)

### Appendix · 附录

$x^2 + y^2 = z^2$ and a second reference.[^a]

```mermaid
graph LR
    A[Draft] --> B[Review] --> C[Deliver]
```

|ID|项目|Quantity|Unit|Amount|备注|
|---|---|---|---|---|---|
"""
    text += "".join(f"|{n}|中文示例|{n}|件|{n*3}|Example|\n" for n in range(1, 61))
    text += "\n[^a]: Footnote text · 脚注正文\n"
    (root / "article.md").write_bytes(text.replace("\n", "\r\n").encode())


def mixed(root, size):
    data = bytearray()
    paragraph = "Mixed 中文段落，包含 **bold** 与 `inline`。Keep the source intact. " * 5 + "\n\n"
    n = 0
    block = "|a|b|\n|-|-|\n|1|2|\n\n$x^2$\n\n![image](tile.png)\n\n"
    while True:
        part = (f"## Section {n}\n\n" + paragraph * 6 + (block if n % 4 == 0 else "")).encode()
        if len(data) + len(part) + 12 > size * 1024:
            break
        data.extend(part)
        n += 1
    data.extend(b"end " + b"z" * (size * 1024 - len(data) - 4))
    (root / f"mixed-{size}.md").write_bytes(data)


def generate(root):
    root.mkdir(parents=True, exist_ok=False)
    article(root)
    (root / "tile.png").write_bytes(png(96))
    for size in (100, 1024):
        mixed(root, size)
    (root / "large.png").write_bytes(png(3072))
    (root / "diagram.md").write_text("# Chart\n\n```mermaid\ngraph LR\nA --> B --> C\n```\n")
    tabs = root / "tabs"
    tabs.mkdir()
    for i in range(30):
        (tabs / f"tab-{i:02}.md").write_bytes(
            (root / "mixed-100.md").read_bytes().replace(b"tile.png", b"../tile.png")
        )
    for count in (0, 15000):
        folder = root / str(count)
        folder.mkdir()
        (folder / "start.md").write_bytes(b"hello\n")
        for i in range(count):
            (folder / f"note-{i:05}.md").write_bytes(b"hello\n")
    hashes = {
        str(f.relative_to(root)): hashlib.sha256(f.read_bytes()).hexdigest()
        for f in sorted(root.glob("*/*")) + sorted(root.glob("*"))
        if f.is_file() and not f.name.startswith("note-")
    }
    (root / "sha256.json").write_text(json.dumps(hashes, indent=2) + "\n")


if __name__ == "__main__":
    p = argparse.ArgumentParser()
    p.add_argument("new_directory", type=Path)
    generate(p.parse_args().new_directory)
