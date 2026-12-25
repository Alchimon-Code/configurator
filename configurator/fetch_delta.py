# -*- coding: utf-8 -*-
"""Загрузчик каталога Delta Electronics (deltronics.ru, официальный дистрибьютор в РФ)."""
import gzip
import html
import json
import os
import re
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'delta')
OUT_FILE = os.path.join(OUT_DIR, 'delta_catalog.json.gz')
HDR = {
    'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/125.0 Safari/537.36',
    'Accept-Language': 'ru-RU,ru;q=0.9',
}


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
    slug = url.rstrip('/').split('/')[-1]
    for attempt in range(2):
        try:
            page = get(url, timeout=10)
            break
        except Exception:
            if attempt == 1:
                return None
            time.sleep(0.35)
    time.sleep(0.06)

    h1m = re.search(r'<h1[^>]*>(.*?)</h1>', page, re.S | re.I)
    h1 = clean_txt(h1m.group(1)) if h1m else ''
    md = re.search(r'<meta[^>]+name=["\']description["\'][^>]+content=["\']([^"\']*)', page, re.I)
    if not md:
        md = re.search(r'<meta[^>]+content=["\']([^"\']*)["\'][^>]+name=["\']description["\']', page, re.I)
    desc = clean_txt(md.group(1)) if md else ''

    # Skip generic group pages without a model code
    sku_cand = slug.upper()
    if not re.search(r'\d', sku_cand) or len(sku_cand) < 5 or len(sku_cand) > 26:
        return None
    if re.search(r'^(FILTR|MODULI|AKSES|SPECIF|KABEL|PULTY|SERIYA|PROCHEE)', sku_cand):
        return None

    name = h1 or desc
    if not name or len(name) < 6:
        return None
    # If h1 is generic series title (e.g. "Источники питания Delta Electronics Chrome"), prepend SKU
    if sku_cand.replace('-', '') not in name.upper().replace('-', ''):
        name = f'{name} {sku_cand}'
    if 'delta' not in name.lower():
        name = f'Delta Electronics {name}'

    ul = url.lower()
    if '/preobrazovateli-chastotyi/' in ul or '/ustrojstva-plavnogo-puska/' in ul:
        cat = 'dl_drv'
        if not re.search(r'преобразователь частоты|преобразователи частоты|упп|плавного пуска', name, re.I):
            name = f'Преобразователь частоты {name}'
        grp = 'Преобразователь частоты' if '/preobrazovateli-chastotyi/' in ul else 'УПП'
    elif '/istochniki-pitaniya/' in ul:
        cat = 'dl_drv'
        grp = 'БП на DIN-рейку'
    elif '/paneli-operatora/' in ul:
        cat = 'dl_plc'
        grp = 'Панель оператора HMI'
    else:
        cat = 'dl_plc'
        grp = 'ПЛК / модуль I/O'

    # Infer series
    series = 'Delta'
    parts = [p for p in ul.split('/catalog/')[1].split('/') if p]
    if len(parts) >= 2:
        sraw = parts[1].replace('seriya-', '').upper()
        if 2 <= len(sraw) <= 14:
            series = sraw

    a = {'series': series, 'group': grp}
    if '/preobrazovateli-chastotyi/' in ul:
        km = re.search(r'(\d+(?:[.,]\d+)?)\s*кВт', name, re.I)
        if km:
            kw = float(km.group(1).replace(',', '.'))
            if 0.05 <= kw <= 1000:
                a['kw'] = kw
        if re.search(r'3\s*ф|380|400|460', name, re.I):
            a['phs'] = '3Ф 380В'
        elif re.search(r'1\s*ф|220|230|240', name, re.I):
            a['phs'] = '1Ф 220В'
    elif '/istochniki-pitaniya/' in ul:
        vm = re.search(r'(12|24|48)V', sku_cand)
        wm = re.search(r'(\d+)W', sku_cand)
        if vm and wm:
            a['pwr'] = f'={vm.group(1)} В {wm.group(1)} Вт'
            if 'в' not in name.lower():
                name += f' (={vm.group(1)} В, {wm.group(1)} Вт, DIN)'

    return {
        'c': cat,
        's': sku_cand,
        'n': name[:175],
        'u': url,
        'p': None,
        'a': a,
    }


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    xml = get('https://deltronics.ru/sitemap.xml', timeout=15)
    locs = [u for u in re.findall(r'<loc>([^<]+)</loc>', xml) if '/catalog/' in u]

    def keep(u, sect, bad=()):
        ul = u.lower()
        if f'/catalog/{sect}/' not in ul:
            return False
        if ul.rstrip('/').count('/') < 5:
            return False
        if any(b in ul for b in ('filtr', 'specifications', 'aksessuaryi', 'moduli-rasshireniya-i-aksessuaryi', 'pultyi-i-kabeli', *bad)):
            return False
        slug = ul.rstrip('/').split('/')[-1]
        return bool(re.search(r'\d', slug)) and len(slug) >= 5

    plc = [u for u in locs if keep(u, 'programmiruemyie-kontrolleryi')][:160]
    hmi = [u for u in locs if keep(u, 'paneli-operatora')][:55]
    vfd = [u for u in locs if keep(u, 'preobrazovateli-chastotyi')][:180]
    psu = [u for u in locs if keep(u, 'istochniki-pitaniya')][:65]
    picked = list(dict.fromkeys(plc + hmi + vfd + psu))
    print(f'[delta] selected {len(picked)} URLs (plc={len(plc)} hmi={len(hmi)} vfd={len(vfd)} psu={len(psu)})', flush=True)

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
    with gzip.open(OUT_FILE, 'wt', encoding='utf-8') as f:
        json.dump({'source': 'https://deltronics.ru', 'count': len(final), 'items': final}, f, ensure_ascii=False)
    print(f'[delta] saved {len(final)} items -> {OUT_FILE}', flush=True)


if __name__ == '__main__':
    main()
