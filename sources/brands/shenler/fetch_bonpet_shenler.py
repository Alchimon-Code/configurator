"""Сбор актуальных цен и недостающих позиций Shenler с https://bonpet.tech/nizkovoltnye-izdeliya/proizvoditel_shenler."""
import json
import os
import re
import ssl
import time
import urllib.error
import urllib.request
from html import unescape

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'bonpet_shenler.json')
CTX = ssl.create_default_context()
UA = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/125.0 Safari/537.36'}

_RE_PRICE = re.compile(r'(\d[\d\s\xa0]*(?:[.,]\d+)?)\s*(?:₽|руб)', re.I)


def fetch(url):
    req = urllib.request.Request(url, headers=UA)
    for attempt in range(4):
        try:
            with urllib.request.urlopen(req, timeout=25, context=CTX) as r:
                return r.read().decode('utf-8', 'replace')
        except urllib.error.HTTPError as e:
            if e.code in (429, 502, 503, 504) and attempt < 3:
                wait = 2.0 * (attempt + 1)
                print(f'  HTTP {e.code} on {url}, retry in {wait:.1f}s...')
                time.sleep(wait)
                continue
            raise


def extract_items(html):
    out = []
    # Разбиваем по ссылкам карточек на /product/<slug> и берём лучший title/alt/text
    matches = list(re.finditer(r'<a[^>]+href="(https://bonpet\.tech/product/([^"#?]+))"[^>]*>(.*?)</a>', html, re.S | re.I))
    by_slug = {}
    for idx, m in enumerate(matches):
        url, slug, inner = m.group(1), m.group(2), m.group(3)
        tag = m.group(0)
        mt = re.search(r'(?:title|alt)="([^"]{6,260})"', tag, re.I)
        txt = unescape(re.sub(r'<[^>]+>|\s+', ' ', inner)).strip()
        cand = unescape(re.sub(r'\s+', ' ', mt.group(1)).strip()) if mt else txt
        if not cand or len(cand) < 6:
            continue
        prev = by_slug.get(slug)
        if prev is None or (len(cand) > len(prev['name']) and 'shenler' in cand.lower()):
            next_end = matches[idx + 1].start() if idx + 1 < len(matches) else len(html)
            chunk = html[m.start():min(len(html), max(m.end() + 900, next_end))]
            # Убираем цены из других карточек: обрезаем на следующем product-layout/product-thumb
            cut = re.search(r'class="[^"]*(?:product-layout|product-thumb|products-list__item)[^"]*"', chunk[40:])
            pchunk = chunk[:40 + cut.start()] if cut else chunk
            price = None
            for pm in _RE_PRICE.finditer(pchunk):
                raw = pm.group(1).replace(' ', '').replace('\xa0', '').replace(',', '.')
                try:
                    val = float(raw)
                    if val > 0:
                        price = int(round(val))
                        break
                except ValueError:
                    pass
            by_slug[slug] = {'slug': slug, 'name': cand, 'price': price, 'url': url}

    for rec in by_slug.values():
        title = rec['name']
        ms = re.search(r'Shenler\s+([A-Za-z0-9][A-Za-z0-9\-\./+]*)', title, re.I)
        sku = ms.group(1).rstrip('.,;') if ms else rec['slug'].upper()
        if not re.match(r'^[A-Za-z0-9][A-Za-z0-9\-\./+]*$', sku):
            continue
        out.append({'sku': sku, 'name': title, 'price': rec['price'], 'url': rec['url']})
    return out


def main():
    all_items = {}
    total = 0
    for pg in range(1, 10):
        url = f'https://bonpet.tech/nizkovoltnye-izdeliya/proizvoditel_shenler?page={pg}'
        print(f'Fetching page {pg}: {url}')
        try:
            html = fetch(url)
        except urllib.error.HTTPError as e:
            if e.code == 404:
                print(f'  page {pg} -> 404 (end of catalog)')
                break
            raise
        items = extract_items(html)
        added = 0
        for it in items:
            key = it['sku'].upper()
            if key not in all_items:
                all_items[key] = it
                added += 1
        print(f'  found {len(items)} items (added {added}, unique total {len(all_items)})')
        if pg == 1:
            mtot = re.search(r'Показано с \d+ по \d+ из (\d+)', html)
            total = int(mtot.group(1)) if mtot else 0
            print(f'  reported total: {total}')
        if not items or added == 0 or (total > 0 and len(all_items) >= total):
            break
        time.sleep(0.3)

    rows = sorted(all_items.values(), key=lambda x: x['sku'])
    with open(OUT, 'w', encoding='utf-8') as f:
        json.dump({'date': '25.12.2026', 'source': 'https://bonpet.tech/nizkovoltnye-izdeliya/proizvoditel_shenler', 'items': rows}, f, ensure_ascii=False, indent=2)
    priced = sum(1 for r in rows if r['price'] is not None)
    print(f'Saved {len(rows)} Shenler items ({priced} priced) -> {OUT}')


if __name__ == '__main__':
    main()
