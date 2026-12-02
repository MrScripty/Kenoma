"""R55a: print the visible text of an HTML article page, one block per line (standard library only).

Usage: python3 -I htmltext.py <page.html> [grep-word ...]
"""

import html.parser
import sys

BLOCK = {"p", "h1", "h2", "h3", "h4", "li", "tr", "caption", "figcaption", "title", "div", "section", "td", "th"}
SKIP = {"script", "style", "noscript"}


class Text(html.parser.HTMLParser):
    def __init__(self):
        super().__init__()
        self.blocks, self.cur, self.skip = [], [], 0

    def handle_starttag(self, tag, attrs):
        if tag in SKIP:
            self.skip += 1
        elif tag in BLOCK:
            self.flush()

    def handle_endtag(self, tag):
        if tag in SKIP:
            self.skip -= 1
        elif tag in BLOCK:
            self.flush()

    def handle_data(self, data):
        if not self.skip:
            self.cur.append(data)

    def flush(self):
        t = " ".join(" ".join(self.cur).split())
        if t:
            self.blocks.append(t)
        self.cur = []


def main():
    p = Text()
    with open(sys.argv[1], encoding="utf-8", errors="replace") as f:
        p.feed(f.read())
    p.flush()
    words = [w.lower() for w in sys.argv[2:]]
    for b in p.blocks:
        if not words or any(w in b.lower() for w in words):
            print(b)


if __name__ == "__main__":
    main()
