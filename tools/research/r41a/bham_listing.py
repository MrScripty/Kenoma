"""R41a: list the BHaM Kaggle data set's licence and files (metadata only).

Reads Kaggle's public, unauthenticated API: the data set's search record (its
licence and total size) and its file list. Downloads nothing.

Run from the repository root: python3 -I tools/research/r41a/bham_listing.py
"""

import json
import urllib.request

OWNER_SLUG = "maximilliantdiaz/bham-biomechanics-hand-modeling-dataset"
AGENT = {"User-Agent": "Mozilla/5.0 (research client)"}


def get(url):
    with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT)) as r:
        return json.load(r)


def main():
    for rec in get("https://www.kaggle.com/api/v1/datasets/list?search=BHaM"):
        if rec.get("ref") == OWNER_SLUG:
            print("title:", rec.get("title"))
            print("licence:", rec.get("licenseName"))
            print("total bytes:", rec.get("totalBytes"))
            print("version:", rec.get("currentVersionNumber"), "updated:", rec.get("lastUpdated"))
    base = "https://www.kaggle.com/api/v1/datasets/list/" + OWNER_SLUG
    token, pages, count, models = "", 0, 0, 0
    while True:
        d = get(base + (("?pageToken=" + token) if token else ""))
        pages += 1
        for f in d.get("datasetFiles", []):
            count += 1
            if f["name"].startswith("OpenSimModels/"):
                models += 1
            else:
                print(f["name"], f.get("totalBytes"))
        token = d.get("nextPageToken") or ""
        if not token or pages > 40:
            break
    print("files:", count, "of which OpenSimModels/:", models)


if __name__ == "__main__":
    main()
