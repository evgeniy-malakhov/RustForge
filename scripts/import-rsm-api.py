"""Extract factual endpoint metadata from the public RSM Web API reference."""
import html
import json
import re
import sys
from pathlib import Path
from urllib.parse import parse_qsl, urlsplit


def plain(markup):
    return html.unescape(re.sub(r"<[^>]+>", "", markup)).strip()


def field(markup, class_name):
    match = re.search(fr'class="{class_name}"[^>]*>(.*?)</(?:code|span)>', markup, re.S)
    return plain(match[1]) if match else ""


def shape(value):
    if isinstance(value, dict):
        return {name: shape(child) for name, child in value.items()}
    if isinstance(value, list):
        return [shape(value[0])] if value else []
    if isinstance(value, str):
        return ""
    if isinstance(value, bool):
        return False
    if isinstance(value, (int, float)):
        return 0
    return None


def endpoints(document):
    for anchor, markup in re.findall(r'<details class="op [^"]+" id="([^"]+)">(.*?)</details>', document, re.S):
        method = field(markup, "op-method")
        route = field(markup, "op-path")
        permission = re.search(r'class="need [^"]+"[^>]*>(.*?)</span>', markup, re.S)
        module, _, level = plain(permission[1]).partition(" · ") if permission else ("other", "", "")
        request = re.search(r'<pre class="tab-panel"><code>(.*?)</code></pre>', markup, re.S)
        request_text = plain(request[1]) if request else ""
        query = []
        lines = request_text.splitlines()
        if lines and " " in lines[0]:
            query = list(dict(parse_qsl(urlsplit(lines[0].split(" ", 1)[1]).query, keep_blank_values=True)))
        parameters = re.search(r'<table class="params">(.*?)</table>', markup, re.S)
        if parameters:
            for cell in re.findall(r"<tr><td>query</td><td>(.*?)</td></tr>", parameters[1], re.S):
                query.extend(token for token in re.findall(r"<code>([A-Za-z][A-Za-z0-9_]*)</code>", cell))
        body = None
        if "\n\n" in request_text:
            try:
                body = shape(json.loads(request_text.split("\n\n", 1)[1]))
            except ValueError:
                pass
        if method and route.startswith("/api/"):
            yield {
                "anchor": anchor, "method": method, "route": route, "module": module,
                "level": level, "query": list(dict.fromkeys(query)), "body": body,
                "multipart": "multipart/form-data" in markup,
            }


source = Path(sys.argv[1]).read_text(encoding="utf-8")
catalog = list(endpoints(source))
if not catalog or len({(item["method"], item["route"]) for item in catalog}) != len(catalog):
    raise SystemExit("The source contains no endpoints or has duplicate routes.")
desktop_catalog = Path(__file__).resolve().parents[1] / "apps" / "desktop" / "src" / "rsm-api.json"
desktop_catalog.write_text(json.dumps(catalog, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
print(f"Extracted {len(catalog)} RSM Web API routes.")
