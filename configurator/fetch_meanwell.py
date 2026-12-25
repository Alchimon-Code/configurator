# -*- coding: utf-8 -*-
"""Загрузчик каталога Mean Well (mean-well.ru, ООО «Микро-Чип»)."""
import gzip
import html
import json
import os
import re
import time
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed

OUT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'sources', 'brands', 'meanwell')
OUT_FILE = os.path.join(OUT_DIR, 'meanwell_catalog.json.gz')
HDR = {
    'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/125.0 Safari/537.36',
    'Accept-Language': 'ru-RU,ru;q=0.9',
}

DIN_PREFIXES = ('HDR-', 'MDR-', 'EDR-', 'NDR-', 'SDR-', 'WDR-', 'TDR-', 'DRC-', 'DUPS', 'DR-UPS')
PSU_PREFIXES = ('LRS-', 'RSP-', 'HLG-', 'ELG-', 'XLG-', 'LPV-')
ALL_PREFIXES = DIN_PREFIXES + PSU_PREFIXES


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


def infer_series(sku):
    su = sku.upper()
    if su.startswith('DR-UPS'):
        return 'DR-UPS'
    if su.startswith('DUPS'):
        return 'DUPS'
    m = re.match(r'^([A-Z]{2,4})-', su)
    return m.group(1) if m else 'Mean Well'


def infer_cat(sku):
    su = sku.upper()
    return 'mw_din' if any(su.startswith(p) for p in DIN_PREFIXES) else 'mw_psu'


def infer_group(sku, name):
    su = sku.upper()
    if su.startswith(('DUPS', 'DR-UPS')):
        return 'DC-UPS модуль'
    if su.startswith('DRC-'):
        return 'БП с зарядкой АКБ (DIN)'
    if any(su.startswith(p) for p in DIN_PREFIXES):
        return 'БП на DIN-рейку'
    if su.startswith(('HLG-', 'ELG-', 'XLG-', 'LPV-')):
        return 'LED-драйвер IP67'
    return 'БП в кожухе IP20'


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
    sku = clean_txt(h1m.group(1)) if h1m else slug
    sku = re.sub(r'\s+', ' ', sku).strip()
    if not sku or len(sku) > 36:
        sku = slug

    md = re.search(r'<meta[^>]+name=["\']description["\'][^>]+content=["\']([^"\']*)', page, re.I)
    if not md:
        md = re.search(r'<meta[^>]+content=["\']([^"\']*)["\'][^>]+name=["\']description["\']', page, re.I)
    desc = clean_txt(md.group(1)) if md else ''
    ti = re.search(r'<title[^>]*>(.*?)</title>', page, re.S | re.I)
    title = clean_txt(ti.group(1)) if ti else ''

    # Build clean Russian name including voltage & wattage for LED/PSU configurator matching
    name = desc
    if name:
        # Take first sentence or up to 130 chars
        name = re.split(r'(?<=[.!?])\s+', name)[0].strip().rstrip('.')
        if len(name) > 135:
            name = name[:132].rsplit(' ', 1)[0]
    if not name or len(name) < 12:
        name = title.replace(' - источник питания MEAN WELL', '').strip() or f'Источник питания Mean Well {sku}'
    if sku.upper() not in name.upper():
        name = f'{sku} — {name}'

    # Extract W, V, A, IP
    a = {'series': infer_series(sku), 'group': infer_group(sku, name)}
    wm = re.search(r'(\d+(?:[.,]\d+)?)\s*(?:Вт|W)\b', name, re.I)
    if not wm:
        wm = re.search(r'^[A-Z]+-(\d+)', sku.upper())
    vm = re.search(r'(\d+(?:[.,]\d+)?)\s*(?:В|V)\b', name)
    if not vm:
        vm2 = re.search(r'-(12|15|24|36|48|5)(?:[A-Z]|$)', sku.upper())
        if vm2:
            vm = vm2
    pwr_parts = []
    if vm:
        v_str = vm.group(1).replace(',', '.')
        pwr_parts.append(f'={v_str} В')
    if wm:
        w_str = wm.group(1).replace(',', '.')
        pwr_parts.append(f'{w_str} Вт')
        if not re.search(r'\d+\s*(?:Вт|W)\b', name, re.I):
            name += f', {w_str} Вт'
    if vm and not re.search(r'\b(?:12|24|48|15|36)\s*[ВV]\b', name):
        name += f', {vm.group(1)} В'
    if pwr_parts:
        a['pwr'] = ' '.join(pwr_parts)
        if vm and wm:
            try:
                cur = round(float(wm.group(1).replace(',', '.')) / float(vm.group(1).replace(',', '.')), 2)
                if 0.05 <= cur <= 200:
                    a['cur'] = cur
            except Exception:
                pass
    ipm = re.search(r'\b(IP\d{2})\b', name, re.I)
    if ipm:
        a['ip'] = ipm.group(1).upper()
    elif sku.upper().startswith(('HLG-', 'ELG-', 'XLG-', 'LPV-')):
        a['ip'] = 'IP67'
    elif sku.upper().startswith(('HDR-', 'MDR-', 'EDR-', 'NDR-', 'SDR-', 'WDR-', 'TDR-', 'DRC-', 'LRS-', 'RSP-')):
        a['ip'] = 'IP20'

    cat = infer_cat(sku)
    if cat == 'mw_din' and not re.search(r'din|дин-?рейк', name, re.I):
        name += ' (DIN-рейка)'

    return {
        'c': cat,
        's': sku.upper(),
        'n': name[:170],
        'u': url,
        'p': None,
        'a': a,
    }


def main():
    os.makedirs(OUT_DIR, exist_ok=True)
    xml = get('https://www.mean-well.ru/sitemap.xml', timeout=15)
    locs = re.findall(r'<loc>([^<]+)</loc>', xml)
    picked = []
    seen_slugs = set()
    for u in locs:
        if '/store/' not in u or '%' in u or '+' in u:
            continue
        slug = u.rstrip('/').split('/')[-1]
        su = slug.upper()
        if not any(su.startswith(p) for p in ALL_PREFIXES):
            continue
        # Skip obscure suffix duplicates like HLG-150H-24AB or coated variants
        if re.search(r'(?:-[A-Z]{2,}|BLANK|DA|DX|D2|ST|V\d)$', su) and not su.startswith(('DR-UPS', 'DUPS')):
            continue
        # Prefer standard 12/24/48/15/36/5V models & UPS
        if not (su.startswith(('DUPS', 'DR-UPS', 'DRC-')) or re.search(r'-(?:5|12|15|24|36|48)(?:[A-Z])?$', su)):
            continue
        if su in seen_slugs:
            continue
        seen_slugs.add(su)
        picked.append(u)

    # Cap sensibly while keeping all core DIN-rail & LED/LRS models
    picked = sorted(picked, key=lambda x: (0 if any(p in x.upper() for p in ('HDR-', 'EDR-', 'NDR-', 'SDR-', 'MDR-', 'LRS-', 'DR-UPS', 'DUPS', 'DRC-')) else 1, x))[:520]
    print(f'[meanwell] selected {len(picked)} URLs from sitemap', flush=True)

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

    # Deduplicate by SKU
    dedup = {}
    for rec in items:
        dedup.setdefault(rec['s'], rec)
    final = sorted(dedup.values(), key=lambda r: (r['c'], r['s']))
    with gzip.open(OUT_FILE, 'wt', encoding='utf-8') as f:
        json.dump({'source': 'https://www.mean-well.ru', 'count': len(final), 'items': final}, f, ensure_ascii=False)
    print(f'[meanwell] saved {len(final)} items -> {OUT_FILE}', flush=True)


if __name__ == '__main__':
    main()
