"""R53a: Europe PMC search and abstract helper (standard library only; run with python3 -I).

Usage:
  python3 -I epmc.py search '<query>' [pageSize]
  python3 -I epmc.py abstract <PMID or DOI>
  python3 -I epmc.py fulltext <PMCID> <out-file>   (saves Europe PMC full-text XML)
"""

import json
import sys
import urllib.parse
import urllib.request

BASE = "https://www.ebi.ac.uk/europepmc/webservices/rest/"


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": "research-client/1.0"})
    with urllib.request.urlopen(req, timeout=240) as r:
        return r.read()


def search(query, size=50, kind="lite"):
    url = BASE + "search?" + urllib.parse.urlencode(
        {"query": query, "format": "json", "pageSize": size, "resultType": kind}
    )
    return json.loads(get(url))


def main():
    cmd = sys.argv[1]
    if cmd == "search":
        size = int(sys.argv[3]) if len(sys.argv) > 3 else 50
        d = search(sys.argv[2], size)
        print("hits", d.get("hitCount"))
        for r in d["resultList"]["result"]:
            print(
                r.get("pmid"), r.get("pmcid"), r.get("doi"), r.get("pubYear"),
                (r.get("authorString") or "")[:40], "|", r.get("title"),
            )
    elif cmd == "abstract":
        key = sys.argv[2]
        q = ("DOI:\"%s\"" % key) if "/" in key else ("EXT_ID:%s AND SRC:MED" % key)
        d = search(q, 1, "core")
        for r in d["resultList"]["result"]:
            print(r.get("authorString"))
            print(r.get("title"))
            print(r.get("journalInfo", {}).get("journal", {}).get("title"),
                  r.get("journalInfo", {}).get("yearOfPublication"),
                  r.get("journalInfo", {}).get("volume"), r.get("pageInfo"),
                  "doi", r.get("doi"), "pmid", r.get("pmid"), "pmcid", r.get("pmcid"),
                  "OA", r.get("isOpenAccess"), r.get("license"))
            print(r.get("abstractText"))
    elif cmd in ("fulltext", "pmc"):
        if cmd == "fulltext":
            url = BASE + sys.argv[2] + "/fullTextXML"
        else:  # NCBI E-utilities copy of a PMC article (author manuscripts included)
            url = ("https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pmc&id="
                   + sys.argv[2].replace("PMC", "") + "&rettype=xml")
        data = get(url)
        with open(sys.argv[3], "wb") as f:
            f.write(data)
        print("saved", len(data))


if __name__ == "__main__":
    main()
