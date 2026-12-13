# Copyright 2026 Roy Woods
# SPDX-License-Identifier: Apache-2.0
"""Write docs/USER_MANUAL.docx from docs/USER_MANUAL.md using only the stdlib."""

import zipfile
from pathlib import Path
from xml.sax.saxutils import escape

root = Path(__file__).resolve().parents[1]
markdown = (root / "docs/USER_MANUAL.md").read_text()
paragraphs = []
for raw in markdown.splitlines():
    line = raw.rstrip()
    if line.startswith("<!--") or line.startswith("```"):
        continue
    if not line:
        paragraphs.append(("p", ""))
        continue
    if line.startswith("# "):
        paragraphs.append(("h1", line[2:]))
    elif line.startswith("## "):
        paragraphs.append(("h2", line[3:]))
    elif line.startswith("### "):
        paragraphs.append(("h3", line[4:]))
    elif line.startswith("- "):
        paragraphs.append(("li", line[2:]))
    else:
        paragraphs.append(("p", line))

def runs(text):
    return escape(text).replace("**", "")

body = []
for kind, text in paragraphs:
    if kind == "p" and text == "":
        body.append("<w:p/>")
        continue
    style = {"h1": "Heading1", "h2": "Heading2", "h3": "Heading3"}.get(kind, "Normal")
    prefix = "• " if kind == "li" else ""
    body.append(
        f'<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr>'
        f"<w:r><w:t xml:space=\"preserve\">{prefix}{runs(text)}</w:t></w:r></w:p>"
    )

document = f"""<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    {''.join(body)}
    <w:sectPr><w:pgSz w:w="12240" w:h="15840"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/></w:sectPr>
  </w:body>
</w:document>
"""

content_types = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>
"""

rels = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>
"""

doc_rels = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>
"""

styles = """<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal"><w:name w:val="Normal"/><w:rPr><w:sz w:val="22"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:rPr><w:b/><w:sz w:val="36"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Heading2"><w:name w:val="heading 2"/><w:rPr><w:b/><w:sz w:val="28"/></w:rPr></w:style>
  <w:style w:type="paragraph" w:styleId="Heading3"><w:name w:val="heading 3"/><w:rPr><w:b/><w:sz w:val="24"/></w:rPr></w:style>
</w:styles>
"""

out = root / "docs/USER_MANUAL.docx"
with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED) as package:
    package.writestr("[Content_Types].xml", content_types)
    package.writestr("_rels/.rels", rels)
    package.writestr("word/document.xml", document)
    package.writestr("word/_rels/document.xml.rels", doc_rels)
    package.writestr("word/styles.xml", styles)
print(f"wrote {out} ({out.stat().st_size} bytes)")
