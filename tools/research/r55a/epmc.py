"""R55a: Europe PMC search helper (standard library only; run with python3 -I).

Usage:
  python3 -I epmc.py search '<query>' [pageSize] [sort]   sort e.g. 'CITED desc' (default) or ''
  python3 -I epmc.py abstract <PMID or DOI>
  python3 -I epmc.py fulltext <PMCID> <out-file>   (Europe PMC full-text XML)
  python3 -I epmc.py pmc <PMCID> <out-file>        (NCBI E-utilities PMC XML)
  python3 -I epmc.py refs <PMID> [pageSize]         (references of a paper)
  python3 -I epmc.py citedby <PMID> [pageSize]      (papers citing it)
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


def search(query, size=50, kind="lite", sort=None):
    params = {"query": query, "format": "json", "pageSize": size, "resultType": kind}
    if sort:
        params["sort"] = sort
    return json.loads(get(BASE + "search?" + urllib.parse.urlencode(params)))


def line(r):
    return " ".join(str(x) for x in (
        r.get("pmid"), r.get("pmcid"), r.get("doi"), r.get("pubYear"),
        (r.get("authorString") or "")[:40], "|", r.get("title"), "| cited", r.get("citedByCount")))


def main():
    cmd = sys.argv[1]
    if cmd == "search":
        size = int(sys.argv[3]) if len(sys.argv) > 3 else 50
        sort = sys.argv[4] if len(sys.argv) > 4 else "CITED desc"
        d = search(sys.argv[2], size, sort=sort or None)
        print("hits", d.get("hitCount"))
        for r in d["resultList"]["result"]:
            print(line(r))
    elif cmd == "abstract":
        key = sys.argv[2]
        q = ("DOI:\"%s\"" % key) if "/" in key else ("EXT_ID:%s AND SRC:MED" % key)
        d = search(q, 1, "core")
        for r in d["resultList"]["result"]:
            print(r.get("authorString"))
            print(r.get("title"))
            j = r.get("journalInfo", {})
            print(j.get("journal", {}).get("title"), j.get("yearOfPublication"), j.get("volume"),
                  j.get("issue"), r.get("pageInfo"), "doi", r.get("doi"), "pmid", r.get("pmid"),
                  "pmcid", r.get("pmcid"), "OA", r.get("isOpenAccess"), r.get("license"))
            print(r.get("abstractText"))
    elif cmd in ("refs", "citedby"):
        size = int(sys.argv[3]) if len(sys.argv) > 3 else 100
        kind = "references" if cmd == "refs" else "citations"
        d = json.loads(get(BASE + "MED/%s/%s?format=json&pageSize=%d" % (sys.argv[2], kind, size)))
        key, sub = ("referenceList", "reference") if cmd == "refs" else ("citationList", "citation")
        for r in (d.get(key) or {}).get(sub, []):
            print(r.get("id"), r.get("pubYear"), (r.get("authorString") or "")[:40], "|", r.get("title"))
    elif cmd in ("fulltext", "pmc"):
        if cmd == "fulltext":
            url = BASE + sys.argv[2] + "/fullTextXML"
        else:
            url = ("https://eutils.ncbi.nlm.nih.gov/entrez/eutils/efetch.fcgi?db=pmc&id="
                   + sys.argv[2].replace("PMC", "") + "&rettype=xml")
        data = get(url)
        with open(sys.argv[3], "wb") as f:
            f.write(data)
        print("saved", len(data))


if __name__ == "__main__":
    main()
