"""R53a: print the plain text of a JATS article XML (body and tables), standard library only.

Usage: python3 -I xmltext.py <file.xml> [grep-word ...]
With grep words, print only paragraphs that contain any of them (case-insensitive).
"""

import sys
import xml.etree.ElementTree as ET


def paragraphs(root):
    for el in root.iter():
        tag = el.tag.split("}")[-1]
        if tag in ("p", "title", "caption", "tr", "label", "abstract"):
            text = " ".join(" ".join(el.itertext()).split())
            if text:
                yield tag, text


def main():
    root = ET.parse(sys.argv[1]).getroot()
    words = [w.lower() for w in sys.argv[2:]]
    for tag, text in paragraphs(root):
        if not words or any(w in text.lower() for w in words):
            print("[%s] %s" % (tag, text))


if __name__ == "__main__":
    main()
