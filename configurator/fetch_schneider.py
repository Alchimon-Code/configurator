# -*- coding: utf-8 -*-
"""Загрузчик каталога Schneider Electric (schneider-pro.ru, параллельный импорт в РФ с ценами)."""
import gzip
import html
import json
import os
import re
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'schneider')
OUT_FILE = os.path.join(OUT_DIR, 'schneider_catalog.json.gz')
HDR = {
    'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/125.0 Safari/537.36',
    'Accept-Language': 'ru-RU,ru;q=0.9',
}

MOD_PAT = re.compile(r'(?:a9f|a9r|a9d|a9n|a9k|ez9|r9f|r9r|r9d|lc1d|lc1e|gv2|lrd|lv4|atv|xb4|xb5|xb7)', re.I)


def get(url, timeout=10):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout) as r:
        data = r.read()
        if r.info().get('Content-Encoding') == 'gzip':
            data = gzip.decompress(data)
        return data.decode('utf-8', 'replace')


def clean_txt(s):
    s = html.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    return re.sub(r'\s+', ' ', s).strip()


def parse_page(url):
    for attempt in range(2):
        try:
            page = get(url, timeout=10)
            break
        except urllib.error.HTTPError as e:
            if e.code == 404:
                return None
            if attempt == 1:
                return None
            time.sleep(0.3)
        except Exception:
            if attempt == 1:
                return None
            time.sleep(0.3)
    time.sleep(0.06)

    h1m = re.search(r'<h1[^>]*>(.*?)</h1>', page, re.S | re.I)
    name = clean_txt(h1m.group(1)) if h1m else ''
    ti = re.search(r'<title[^>]*>(.*?)</title>', page, re.S | re.I)
    title = clean_txt(ti.group(1)) if ti else ''
    if not name or len(name) < 8:
        return None

    # SKU from slug tail or end of h1
    slug = url.rstrip('/').split('/')[-1].replace('.html', '')
    sm = re.search(r'-([a-z0-9]{6,14})$', slug, re.I)
    sku = sm.group(1).upper() if sm else slug.upper()[-16:]
    # Confirm SKU in h1 if available
    hm = re.search(r'\b([A-Z]{1,4}\d[A-Z0-9]{4,12})\b', name)
    if hm:
        sku = hm.group(1).upper()

    pm = re.search(r'по\s+цене\s+([\d\s]+)\s*руб', title, re.I)
    price = None
    if pm:
        pv = int(re.sub(r'\s+', '', pm.group(1)))
        if 50 <= pv <= 10_000_000:
            price = pv

    is_mod = bool(MOD_PAT.search(slug)) or bool(re.search(r'acti\s*9|easy\s*9|resi\s*9|tesys|compact\s*nsx|выключател.*автомат|дифавтомат|узо|контактор|рубильник', name, re.I))
    cat = 'se_mod' if is_mod else 'se_eui'

    # Extract series & electrical attributes
    series = 'Schneider Electric'
    for rx, label in [
        (r'acti\s*9', 'Acti 9'), (r'easy\s*9', 'Easy9'), (r'resi\s*9', 'Resi9'),
        (r'tesys', 'TeSys'), (r'compact\s*nsx', 'Compact NSX'), (r'altivar', 'Altivar'),
        (r'harmony', 'Harmony'), (r'sedna', 'Sedna'), (r'unica', 'Unica'),
        (r'atlas\s*design', 'AtlasDesign'), (r'glossa', 'Glossa'),
    ]:
        if re.search(rx, name, re.I):
            series = label
            break

    a = {'series': series}
    if re.search(r'автоматический выключатель', name, re.I):
        a['group'] = 'Автомат (MCB/MCCB)'
    elif re.search(r'дифавтомат|авдт|дифференц', name, re.I):
        a['group'] = 'Дифавтомат / УЗО'
    elif re.search(r'узо|вдт', name, re.I):
        a['group'] = 'УЗО'
    elif re.search(r'контактор', name, re.I):
        a['group'] = 'Контактор'
    elif re.search(r'розетк', name, re.I):
        a['group'] = 'Розетка'
    elif re.search(r'рамк', name, re.I):
        a['group'] = 'Рамка'
    elif re.search(r'выключатель', name, re.I):
        a['group'] = 'Выключатель'
    else:
        a['group'] = 'Модульная / ЭУИ'

    pol = re.search(r'\b([1-4]P(?:\+N)?)\b', name, re.I)
    if pol:
        a['poles'] = pol.group(1).upper()
    cm = re.search(r'\b(\d+(?:[.,]\d+)?)\s*[AА]\b', name)
    if cm:
        try:
            cv = float(cm.group(1).replace(',', '.'))
            if 0.5 <= cv <= 1600:
                a['cur'] = int(cv) if cv == int(cv) else cv
        except Exception:
            pass
    crv = re.search(r'\(([BCD])\)|\bкрив(?:ая|\.)\s*([BCD])\b', name)
    if crv:
        a['curve'] = (crv.group(1) or crv.group(2)).upper()
    lk = re.search(r'\b(10|30|100|300)\s*(?:mA|мА)\b', name, re.I)
    if lk:
        a['leak'] = int(lk.group(1))

    return {
        'c': cat,
        's': sku,
        'n': name[:170],
        'u': url,
        'p': price,
        'a': a,
    }


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    xml = get('https://schneider-pro.ru/sitemap.xml', timeout=15)
    prods = [u for u in re.findall(r'<loc>([^<]+)</loc>', xml) if '/products/' in u]
    mod_urls = [u for u in prods if MOD_PAT.search(u)]
    eui_urls = [u for u in prods if not MOD_PAT.search(u) and any(k in u.lower() for k in ('unica', 'sedna', 'atlas', 'rozetk', 'vyklyuch', 'ramk'))]
    picked = mod_urls[:360] + eui_urls[:140]
    print(f'[schneider] total={len(prods)} mod={len(mod_urls)} eui={len(eui_urls)} selected={len(picked)}', flush=True)

    items = []
    with ThreadPoolExecutor(max_workers=5) as ex:
        futs = {ex.submit(parse_page, u): u for u in picked}
        done = 0
        for f in as_completed(futs):
            done += 1
            rec = f.result()
            if rec:
                items.append(rec)
            if done % 100 == 0:
                print(f'  fetched {done}/{len(picked)} -> {len(items)} ok', flush=True)

    dedup = {}
    for rec in items:
        dedup.setdefault(rec['s'], rec)
    final = sorted(dedup.values(), key=lambda r: (r['c'], r['s']))
    priced = sum(1 for r in final if r['p'] is not None)
    with gzip.open(OUT_FILE, 'wt', encoding='utf-8') as f:
        json.dump({'source': 'https://schneider-pro.ru', 'count': len(final), 'priced': priced, 'items': final}, f, ensure_ascii=False)
    print(f'[schneider] saved {len(final)} items ({priced} priced) -> {OUT_FILE}', flush=True)


if __name__ == '__main__':
    main()
