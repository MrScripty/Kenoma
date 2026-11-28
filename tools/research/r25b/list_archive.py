"""List an Apache directory index on archive.simtk.org recursively, with the listed sizes.

Usage (standard library only):
    python3 -I tools/research/r25b/list_archive.py <url ending in /> [max depth] [skip regex]

Prints one line per file: listed size (as the index prints it, e.g. 2.0K, 17K, 24M) and URL.
Used by R25b to size the MULTIS downloads before fetching (nothing is downloaded here).
"""
import re
import sys
import time
import urllib.request

ROW = re.compile(r'<a href="([^"?][^"]*)">[^<]*</a>\s*(?:</td><td[^>]*>)?\s*([0-9]{2}-[A-Za-z]{3}-[0-9]{4} [0-9:]+|[0-9-]{10} [0-9:]+)\s*(?:</td><td[^>]*>)?\s*([0-9.]+[KMG]?|-)')


def get(url):
    for i in range(3):
        try:
            with urllib.request.urlopen(url, timeout=60) as r:
                return r.read().decode("utf-8", "replace")
        except Exception as e:  # noqa: BLE001 - retry then report
            err = e
            time.sleep(2)
    print("FAIL", url, err, file=sys.stderr)
    return ""


def walk(url, depth, skip):
    for href, _date, size in ROW.findall(get(url)):
        if href.startswith("http") or href.startswith("/"):
            if not href.startswith(url):
                continue
            href = href[len(url):]
        full = url + href
        if skip and re.search(skip, full):
            continue
        if href.endswith("/"):
            if depth > 0:
                walk(full, depth - 1, skip)
            else:
                print(f"DIR\t{full}")
        else:
            print(f"{size}\t{full}", flush=True)


if __name__ == "__main__":
    walk(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 3, sys.argv[3] if len(sys.argv) > 3 else None)
