#!/usr/bin/env python3
"""Step 1c. Fetch the remaining licence evidence.

  * the archive's site-wide terms of use (PDF linked from the licence page),
  * the Japanese licence page (to check it says the same as the English one),
  * the licence statement on the original BodyParts3D web site, which still
    names the older CC BY-SA 2.1 Japan licence.

Run:  python3 -I -B scripts/fetch_license_documents.py
"""
import hashlib
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import bp3d_common as c  # noqa: E402

DOCUMENTS = [
    ('archive_terms_of_use_en.pdf', c.ARCHIVE_SITE + '/files/nbdc_riyou_kiyaku_en.pdf', 3_000_000),
    ('archive_license_page_ja.html', c.ARCHIVE_SITE + '/jp/bodyparts3d/lic.html', 400_000),
    ('original_site_license_page_ja.html',
     'https://lifesciencedb.jp/bp3d/info_en/license/index.html', 400_000),
    ('original_site_download_page_ja.html',
     'https://lifesciencedb.jp/bp3d/info_en/download/index.html', 400_000),
    ('cc-by-sa-2.1-jp-deed-en.html',
     'https://creativecommons.org/licenses/by-sa/2.1/jp/deed.en', 400_000),
]


def main():
    session = c.Session(budget_bytes=10 * 1024 ** 2)
    pins, failures = {}, []
    for name, url, limit in DOCUMENTS:
        try:
            data = session.fetch(url, limit, note='document ' + name)
        except Exception as error:
            failures.append({'name': name, 'url': url, 'error': repr(error)})
            print('FAILED', name, error, flush=True)
            continue
        (c.SOURCES / name).write_bytes(data)
        pins[name] = {'url': url, 'final_url': session.log[-1]['final_url'],
                      'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest(),
                      'last_modified': session.log[-1]['headers'].get('Last-Modified'),
                      'fetched_utc': session.log[-1]['completed_utc']}
        print('ok', name, len(data), flush=True)
    (c.AUDIT / 'license_document_pins.json').write_text(
        json.dumps({'documents': pins, 'failures': failures}, indent=1) + '\n')
    session.write_log(c.AUDIT / 'license_document_download_log.json')
    return 1 if failures else 0


if __name__ == '__main__':
    raise SystemExit(main())
