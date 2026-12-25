# -*- coding: utf-8 -*-
"""Сбор официального каталога RUBEZH (products.rubezh.ru): АСПС R3, ОС, СОУЭ Sonar, ИБП, СКУД Strazh."""
import concurrent.futures
import gzip
import html as hmod
import json
import os
import re
import ssl
import time
import urllib.request

BASE = 'https://products.rubezh.ru'
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, 'rubezh_catalog.json.gz')
CTX = ssl.create_default_context()
CTX.check_hostname = False
CTX.verify_mode = ssl.CERT_NONE
HDR = {'User-Agent': 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/131.0 Safari/537.36', 'Accept': 'text/html,application/xhtml+xml'}

SECTIONS = [
    ('/catalog/isb_rubezh_r3/', 'rb_aps', 'ИСБ RUBEZH R3', 3),
    ('/catalog/skud_rubezh_strazh/', 'rb_skud', 'СКУД RUBEZH Strazh', 2),
    ('/catalog/izveshchateli_neadresnye/', 'rb_aps', 'Извещатели неадресные', 2),
    ('/catalog/okhrannaya_signalizatsiya/', 'rb_aps', 'Охранная сигнализация', 2),
    ('/catalog/opoveshchateli_neadresnye/', 'rb_aps', 'Оповещатели', 1),
    ('/catalog/istochniki_pitaniya/', 'rb_aps', 'Источники питания', 1),
    ('/catalog/istochniki_pitaniya_neadresnye/', 'rb_aps', 'ИБП неадресные', 1),
    ('/catalog/soue_sonar_rubezh/', 'rb_aps', 'СОУЭ Sonar', 2),
    ('/catalog/avtomatizirovannye_sistemy_upravleniya/', 'rb_aps', 'Шкафы АСУП / ШУН', 1),
]


def fetch(url, timeout=18):
    for attempt in range(2):
        try:
            time.sleep(0.35)
            req = urllib.request.Request(url, headers=HDR)
            with urllib.request.urlopen(req, timeout=timeout, context=CTX) as r:
                return r.read().decode('utf-8', 'replace')
        except Exception:
            if attempt == 1:
                raise
            time.sleep(1.5)


def clean_txt(s):
    s = hmod.unescape(re.sub(r'<[^>]+>', ' ', s or ''))
    s = s.replace('\u00a0', ' ').replace('\t', ' ')
    return re.sub(r'\s+', ' ', s).strip()


def parse_price(blk):
    m = re.search(r'class="products-grid__price[^"]*"[^>]*>\s*<span[^>]*>(.*?)</span>', blk, re.S)
    if not m:
        return None
    t = clean_txt(m.group(1))
    m2 = re.search(r'([\d\s]+(?:[.,]\d{1,2})?)', t)
    if not m2:
        return None
    raw = m2.group(1).replace(' ', '').replace(',', '.')
    try:
        v = float(raw)
        return round(v, 2) if 10 <= v <= 1e7 else None
    except ValueError:
        return None


def detect_group(text, def_g):
    t = text.lower()
    if any(k in t for k in ['скуд', 'strazh', 'контроллер str', 'контроллер доступа', 'считывател', 'турникет', 'замок', 'кнопка выхода', 'карта доступа', 'брелок']):
        return 'СКУД Strazh'
    if any(k in t for k in ['дымов', 'ип 212', 'ип212', 'теплов', 'ип 101', 'ип101', 'пламени', 'ипр', 'ручной']):
        return 'Пожарные извещатели'
    if any(k in t for k in ['охран', 'ио ', 'объемн', 'объёмн', 'акустич', 'геркон', 'магнитоконтакт', 'разбития']):
        return 'Охранные извещатели'
    if any(k in t for k in ['оповещат', 'табло', 'сирен', 'sonar', 'громкоговор', 'опоп']):
        return 'СОУЭ и оповещатели'
    if any(k in t for k in ['ивэпр', 'ибп', 'источник пит', 'аккумулятор', 'блок питания']):
        return 'Источники питания ИВЭПР'
    if any(k in t for k in ['ппк', 'рубеж-2оп', 'би ', 'кау', 'пульт', 'панель управлен']):
        return 'ППК / ППУ RUBEZH'
    if any(k in t for k in ['шун', 'шуз', 'шкаф', 'мду', 'мпт', 'рм-', 'рм1', 'рм4', 'изолятор']):
        return 'Модули и шкафы АСУП'
    return def_g


def parse_page(path, page, cat, def_g):
    url = f'{BASE}{path}?PAGEN_1={page}' if page > 1 else f'{BASE}{path}'
    try:
        h = fetch(url)
    except Exception as e:
        print(f'  WARN {url}: {e}')
        return []
    out = []
    parts = re.split(r'class="products-grid__col js-show_more--item"', h)[1:]
    for part in parts:
        seg = part[:16000]
        hm = re.search(r'href="(/products/[^"#?]+/)"', seg)
        tm = re.search(r'class="products-grid__title[^"]*"[^>]*>(.*?)</div>', seg, re.S)
        if not hm or not tm:
            continue
        href = hm.group(1)
        sku = clean_txt(tm.group(1))
        if not sku or len(sku) < 2:
            continue
        dm = re.search(r'class="products-grid__desc[^"]*"[^>]*>(.*?)</div>', seg, re.S)
        desc = clean_txt(dm.group(1)) if dm else ''
        desc = desc.rstrip('.… ').strip()
        price = parse_price(seg)
        name = f'{sku} — {desc}' if desc and sku.lower() not in desc.lower() else (desc or sku)
        if 'rubezh' not in name.lower() and 'рубеж' not in name.lower():
            name = f'{name} RUBEZH'
        grp = detect_group(sku + ' ' + desc, def_g)
        real_cat = 'rb_skud' if (cat == 'rb_skud' or grp == 'СКУД Strazh') else 'rb_aps'
        ser = 'R3' if 'r3' in (sku + ' ' + href).lower() else ('Strazh' if real_cat == 'rb_skud' else ('Sonar' if 'sonar' in (sku + ' ' + desc).lower() else 'RUBEZH'))
        out.append({
            's': sku[:32],
            'c': real_cat,
            'n': name[:150],
            'p': price,
            'u': BASE + href,
            'a': {'group': grp, 'series': ser},
        })
    return out


def main():
    by_key = {}
    tasks = [(path, pg, cat, def_g) for path, cat, def_g, max_p in SECTIONS for pg in range(1, max_p + 1)]
    with concurrent.futures.ThreadPoolExecutor(max_workers=2) as ex:
        futs = [ex.submit(parse_page, *t) for t in tasks]
        for f in concurrent.futures.as_completed(futs):
            for r in f.result():
                k = r['s']
                cur = by_key.get(k)
                if cur is None or (cur.get('p') is None and r.get('p') is not None):
                    by_key[k] = r

    items = sorted(by_key.values(), key=lambda x: (x['c'], x['s']))
    priced = sum(1 for x in items if x.get('p') is not None)
    by_cat = {}
    for x in items:
        by_cat[x['c']] = by_cat.get(x['c'], 0) + 1
    with gzip.open(OUT, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump({'brand': 'RUBEZH', 'site': BASE, 'items': items}, f, ensure_ascii=False, separators=(',', ':'))
    print(f'Saved {OUT}: total={len(items)}, priced={priced}, cats={by_cat}')


if __name__ == '__main__':
    main()
