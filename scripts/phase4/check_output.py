"""Verify built-in files exported after inserting xyz at the start of article.md."""

from pathlib import Path
import argparse
import hashlib
import json
import re
import subprocess
import xml.etree.ElementTree as ET
import zipfile

parser = argparse.ArgumentParser()
parser.add_argument("original", type=Path)
parser.add_argument("export_folder", type=Path)
args = parser.parse_args()
root = args.export_folder
source, word, pdf = [root / ("article." + ext) for ext in ("md", "docx", "pdf")]
assert source.read_bytes() == args.original.read_bytes()
assert b"\r\n" in source.read_bytes()
report = {
    "sha256": {f.name: hashlib.sha256(f.read_bytes()).hexdigest() for f in (source, word, pdf)}
}
with zipfile.ZipFile(word) as archive:
    assert archive.testzip() is None
    xml = ET.fromstring(archive.read("word/document.xml"))
    text = "".join(xml.itertext())
    notes = "".join(ET.fromstring(archive.read("word/footnotes.xml")).itertext())
    assert "xyz# Delivery" in text and "missing.png" in text and "脚注正文" in notes
    assert len(xml.findall(".//{*}oMath")) == 1
    assert len(xml.findall(".//{*}tr")) == 61
    images = [n for n in archive.namelist() if n.startswith("word/media/")]
    assert len(images) == 2
    report["word"] = dict(
        images=images,
        rows=61,
        omml=1,
        footnote_references=len(xml.findall(".//{*}footnoteReference")),
    )


def poppler(command, *args):
    return subprocess.check_output([command, *args], text=True)


info = poppler("pdfinfo", pdf)
assert re.search(r"Pages:\s+3\b", info) and "(A4)" in info
pages = poppler("pdftotext", "-layout", pdf, "-").strip().split("\f")
assert len(pages) == 3
assert all(value in pages[0] for value in ("xyz# Delivery", "脚注正文", "missing.png", "graph LR"))
for i, page in enumerate(pages):
    assert f"{i+1}/3" in page and "Quantity" in page
assert list(map(int, re.findall(r"^(\d+)\s+中文示例", "\n".join(pages), re.M))) == list(
    range(1, 61)
)
fonts = poppler("pdffonts", pdf).splitlines()[2:]
assert fonts and all(re.search(r"yes\s+yes\s+yes", f) for f in fonts)
report["pdf"] = dict(
    pages=len(pages), size="A4", data_rows=60, embedded_fonts=[f.split()[0] for f in fonts]
)
print(json.dumps(report, indent=2))
