# -*- coding: utf-8 -*-
"""Сбор официального каталога Arlight (arlight.ru): источники питания, диммеры/контроллеры, ЭУИ и LED-ленты."""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import urllib.request

BASE = 'https://arlight.ru'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'arlight_catalog.json.gz')
CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36'}

SECTIONS = [
    ('ar_psu', '/catalog/istochniki-pitaniya-64/', 25),
    ('ar_ctrl', '/catalog/sistemy-upravleniya-i-avtomatizaczii-392/', 20),
    ('ar_eui', '/catalog/elektroustanovochnye-izdeliya-316/', 15),
    ('ar_led', '/catalog/svetodiodnye-lenty-332/', 12),
]


def fetch(url, timeout=14):
    req = urllib.request.Request(url, headers=HDR)
    with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
        return r.read().decode('utf-8', 'replace')


def clean_txt(s):
    s = hmod.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    s = s.replace('\u00a0', ' ')
    return re.sub(r'\s+', ' ', s).strip()


def parse_card_price(blk):
    m = re.search(r'class="value"[^>]*>\s*([\d\s]+)(?:<sup[^>]*>(\d{1,2})</sup>)?', blk)
    if not m:
        return None
    whole = re.sub(r'\s+', '', m.group(1))
    frac = m.group(2) or '0'
    try:
        v = float(f'{whole}.{frac}')
        return round(v, 2) if 0 < v < 1e7 else None
    except ValueError:
        return None


def extract_attrs(cat, name):
    a = {}
    t = name.lower()
    # Series prefix (ARPV, ARV, ARS, ARDV, ARL, SR, SMART, etc.)
    sm = re.search(r'\b(ARPV|ARV|ARS|ARDV|ARJ|AR-P|ARL|RT-[A-Z0-9]+|SR-[A-Z0-9]+|SMART-[A-Z0-9]+|SPV-[A-Z0-9]+|ST-[A-Z0-9]+)\b', name)
    if sm:
        a['series'] = sm.group(1)
    ipm = re.search(r'\b(IP\s*\d{2})\b', name, re.I)
    if ipm:
        a['ip'] = ipm.group(1).replace(' ', '').upper()
    pm = re.search(r'\b(5|12|24|36|48|230)\s*V\b', name, re.I)
    if pm:
        v = pm.group(1)
        a['pwr'] = f'{v}В AC' if v == '230' else f'{v}В DC'
    cm = re.search(r'(\d+(?:[.,]\d+)?)\s*A\b', name)
    if cm:
        try:
            cv = float(cm.group(1).replace(',', '.'))
            if cv <= 200:
                a['cur'] = int(cv) if cv.is_integer() else cv
        except ValueError:
            pass
    if cat == 'ar_psu':
        if 'din' in t or 'дин-рейк' in t:
            a['group'] = 'DIN-рейка'
        elif a.get('ip') in ('IP65', 'IP66', 'IP67', 'IP68') or 'гермет' in t:
            a['group'] = 'Герметичный IP65–67'
        elif 'dali' in t or '0-10' in t or 'triac' in t or 'диммир' in t:
            a['group'] = 'Диммируемый БП'
        else:
            a['group'] = 'Интерьерный IP20'
    elif cat == 'ar_ctrl':
        if 'dali' in t:
            a['group'] = 'DALI'
        elif 'dmx' in t:
            a['group'] = 'DMX512'
        elif '0-10' in t or 'triac' in t:
            a['group'] = '0-10В / Triac'
        elif 'пульт' in t or 'панел' in t or 'выключат' in t:
            a['group'] = 'Панели и пульты'
        elif 'усилител' in t:
            a['group'] = 'Усилители сигнала'
        else:
            a['group'] = 'Контроллеры / диммеры'
    elif cat == 'ar_eui':
        if 'рамк' in t:
            a['group'] = 'Рамки'
        elif 'розетк' in t:
            a['group'] = 'Розетки'
        elif 'выключат' in t or 'переключат' in t:
            a['group'] = 'Выключатели'
        elif 'диммер' in t:
            a['group'] = 'Диммеры'
        elif 'терморегул' in t:
            a['group'] = 'Терморегуляторы'
        else:
            a['group'] = 'ЭУИ и аксессуары'
    elif cat == 'ar_led':
        if 'cob' in t:
            a['group'] = 'COB сплошное свечение'
        elif 'rgbw' in t or 'rgb' in t:
            a['group'] = 'RGB / RGBW'
        elif 'mix' in t or 'cct' in t:
            a['group'] = 'MIX (переменная темп.)'
        elif a.get('pwr') == '24В DC':
            a['group'] = 'Лента 24В'
        elif a.get('pwr') == '12В DC':
            a['group'] = 'Лента 12В'
        else:
            a['group'] = 'Светодиодная лента'
    return a


def parse_page(cat, path, page):
    url = f'{BASE}{path}?page={page}' if page > 1 else f'{BASE}{path}'
    h = fetch(url)
    # Split by card containers
    parts = re.split(r'<div class="card"[^>]*>', h)[1:]
    out = []
    for part in parts:
        # Stop at card footer boundary
        seg = part[:4500]
        am = re.search(r'Арт\.:\s*([0-9A-Za-z()\-_/]+)', seg)
        tm = re.search(r'class="card__title"[^>]*>.*?<a[^>]+href="(/catalog/product/[^"#?]+)"[^>]*>(.*?)</a>', seg, re.S)
        if not tm:
            continue
        href, raw_name = tm.group(1), clean_txt(tm.group(2))
        if am:
            sku = am.group(1).strip()
        else:
            sm = re.search(r'/product/([^/]+)/', href)
            sku = sm.group(1).upper() if sm else None
        if not sku or not raw_name:
            continue
        name = raw_name if 'arlight' in raw_name.lower() else f'{raw_name} Arlight'
        price = parse_card_price(seg)
        out.append({
            's': sku,
            'c': cat,
            'n': name,
            'p': price,
            'u': BASE + href,
            'a': extract_attrs(cat, raw_name),
        })
    return out


def main():
    items_by_sku = {}
    for cat, path, max_p in SECTIONS:
        h1 = fetch(f'{BASE}{path}')
        pages_found = [int(x) for x in re.findall(r'[?&]page=(\d+)', h1)]
        total_p = min(max_p, max(pages_found)) if pages_found else 1
        print(f'Arlight {cat}: total_pages_found={max(pages_found) if pages_found else 1}, fetching 1..{total_p}')
        with concurrent.futures.ThreadPoolExecutor(max_workers=6) as ex:
            futs = [ex.submit(parse_page, cat, path, pg) for pg in range(1, total_p + 1)]
            for f in concurrent.futures.as_completed(futs):
                try:
                    for r in f.result():
                        cur = items_by_sku.get(r['s'])
                        if cur is None or (cur.get('p') is None and r.get('p') is not None):
                            items_by_sku[r['s']] = r
                except Exception as e:
                    print(f'  WARN {cat}: {e}')

    items = sorted(items_by_sku.values(), key=lambda x: (x['c'], x['s']))
    priced = sum(1 for x in items if x.get('p') is not None)
    by_cat = {}
    for x in items:
        by_cat[x['c']] = by_cat.get(x['c'], 0) + 1
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'brand': 'Arlight', 'site': BASE, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Saved {OUT}: total={len(items)}, priced={priced}, cats={by_cat}')


if __name__ == '__main__':
    main()
