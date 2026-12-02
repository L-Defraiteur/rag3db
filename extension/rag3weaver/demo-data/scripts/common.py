"""Shared helpers: the data directory, polite HTTP calls, image checks, Wikimedia calls with 429 back-off."""
import concurrent.futures as cf
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request

USER_AGENT = {"User-Agent": "rag3weaver-demo-data/0.1 (research prototype)"}


def data_dir():
    """The directory that holds the downloaded sources and the extracts: `DEMO_DATA_DIR`, else the current directory."""
    d = os.environ.get("DEMO_DATA_DIR") or os.getcwd()
    os.makedirs(d, exist_ok=True)
    return d


def path(*parts):
    p = os.path.join(data_dir(), *parts)
    os.makedirs(os.path.dirname(p), exist_ok=True)
    return p


def limit():
    """`DEMO_LIMIT=n` caps the network calls of a script, for a quick trial run."""
    return int(os.environ["DEMO_LIMIT"]) if os.environ.get("DEMO_LIMIT") else None


def get(url, timeout=30, retries=4, accept=None):
    """GET with retries on transient errors and 429/5xx; returns bytes, or raises the last HTTPError (404 at once)."""
    headers = dict(USER_AGENT, **({"Accept": accept} if accept else {}))
    for attempt in range(retries):
        try:
            return urllib.request.urlopen(urllib.request.Request(url, headers=headers), timeout=timeout).read()
        except urllib.error.HTTPError as e:
            if e.code == 404 or attempt == retries - 1:
                raise
            time.sleep(int(e.headers.get("Retry-After") or 0) or 10 * (attempt + 1))
        except Exception:
            if attempt == retries - 1:
                raise
            time.sleep(10 * (attempt + 1))


def download(url, dest):
    if not os.path.exists(dest):
        data = get(url, timeout=120)
        with open(dest, "wb") as f:
            f.write(data)
    return os.path.getsize(dest)


def image_status(url, head_only=False):
    """`ok`, `missing` (no URL), `HTTP <code>`, `not an image` or `error <kind>`. HEAD first, GET when HEAD is refused
    (unless `head_only`: the photos of Inside Airbnb are never downloaded)."""
    if not url:
        return "missing"
    for method in ("HEAD",) if head_only else ("HEAD", "GET"):
        try:
            r = urllib.request.urlopen(urllib.request.Request(url, headers=USER_AGENT, method=method), timeout=20)
            ctype = r.headers.get("Content-Type", "")
            return "ok" if r.status == 200 and (head_only or ctype.startswith("image")) else f"not an image ({r.status} {ctype})"
        except urllib.error.HTTPError as e:
            if method == "GET" or head_only or e.code not in (403, 405):
                return f"HTTP {e.code}"
        except Exception as e:
            if method == "GET" or head_only:
                return f"error {type(e).__name__}"
    return "unknown"


def check_images(items, workers=8, head_only=False):
    """`items` = [(key, url)] -> {key: status}."""
    with cf.ThreadPoolExecutor(workers) as ex:
        return dict(zip([k for k, _ in items], ex.map(lambda it: image_status(it[1], head_only), items)))


def download_images(items, folder, pause=0.0):
    """`items` = [(name, url)] -> number saved in `folder`."""
    os.makedirs(folder, exist_ok=True)
    saved = 0
    for name, url in items:
        try:
            ext = os.path.splitext(url.split("?")[0])[1] or ".jpg"
            with open(os.path.join(folder, name + ext), "wb") as f:
                f.write(get(url))
            saved += 1
            time.sleep(pause)
        except Exception as e:
            print("download failed", name, url, e, file=sys.stderr)
    return saved


def wikimedia(base, pause=1.0, **params):
    """One MediaWiki API call (`base` = https://xx.wikibooks.org, https://commons.wikimedia.org …), one at a time."""
    params["format"] = "json"
    data = json.loads(get(base + "/w/api.php?" + urllib.parse.urlencode(params), timeout=40, retries=6))
    time.sleep(pause)
    return data
