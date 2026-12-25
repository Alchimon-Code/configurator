# -*- coding: utf-8 -*-
"""Экспорт и обновление актуальных цен с официальных сайтов производителей.

Режимы:
  py -3 configurator/update_prices.py            # экспорт prices_meta.json и prices_live.json.gz из текущего konfigurator.html
  py -3 configurator/update_prices.py --refresh  # скачать свежие прайсы официальных сайтов (IEK, ОВЕН, ONI, WB, VEDA MC),
                                                 # пересобрать konfigurator.html, version.json, prices_meta.json и prices_live.json.gz
"""
import base64
import datetime
import gzip
import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..'))
HTML_PATH = os.path.join(HERE, 'konfigurator.html')
META_PATH = os.path.join(HERE, 'prices_meta.json')
FEED_PATH = os.path.join(HERE, 'prices_live.json.gz')

BRAND_SRC = {
    'e': ('EKF', 'ekfgroup.com (РРЦ с НДС)'),
    'k': ('КЭАЗ', 'keaz.ru (с НДС)'),
    'o': ('ОВЕН + MEYERTEC', 'owen.ru/price (с НДС)'),
    'i': ('IEK', 'iek.ru/products/price (РРЦ с НДС)'),
    'v': ('VEDA MC', 'drives.ru (с НДС)'),
    'm': ('ONI', 'oni-system.com (с НДС)'),
    'w': ('Wiren Board', 'wirenboard.com (с НДС)'),
    'p': ('Провенто', 'provento-electro.ru (с НДС)'),
    'n': ('Chint', 'chint.ru / ensmas.ru'),
    's': ('Systeme Electric', 'systeme.ru'),
    'd': ('Dekraft', 'dek.ru'),
    'h': ('Shenler', 'bonpet.tech'),
    'l': ('Selectric', 'selectric.ru'),
    'z': ('Меандр', 'meandr.ru/prices (с НДС)'),
    'u': ('Промрукав', 'b2b.promrukav.ru (с НДС)'),
    'nv': ('Новатек-Электро', 'novatek-electro.ru (с НДС)'),
    'bl': ('НВП «Болид»', 'bolid.ru/sale/price (с НДС)'),
    'wk': ('Werkel', 'werkel.ru (с НДС)'),
    'ar': ('Arlight', 'arlight.ru (с НДС)'),
    'rs': ('НПК «РЭЛСИБ»', 'relsib.com (с НДС)'),
    'rb': ('RUBEZH / Рубеж', 'products.rubezh.ru (РРЦ с НДС)'),
    'pc': ('PERCo', 'perco.ru (с НДС)'),
}

REFRESH_SCRIPTS = [
    ('IEK', os.path.join(ROOT, 'sources', 'brands', 'iek', 'fetch_iek_price.py')),
    ('ОВЕН', os.path.join(ROOT, 'sources', 'brands', 'owen', 'fetch_owen.py')),
    ('ONI', os.path.join(ROOT, 'sources', 'brands', 'oni', 'fetch_oni.py')),
    ('Wiren Board', os.path.join(ROOT, 'sources', 'brands', 'wirenboard', 'fetch_wb.py')),
    ('VEDA MC', os.path.join(ROOT, 'sources', 'brands', 'veda', 'fetch_veda.py')),
    ('Меандр', os.path.join(ROOT, 'sources', 'brands', 'meandr', 'fetch_meandr.py')),
    ('Промрукав', os.path.join(ROOT, 'sources', 'brands', 'promrukav', 'fetch_promrukav.py')),
    ('Новатек-Электро', os.path.join(ROOT, 'sources', 'brands', 'novatek', 'fetch_novatek.py')),
    ('НВП «Болид»', os.path.join(ROOT, 'sources', 'brands', 'bolid', 'fetch_bolid.py')),
    ('Werkel', os.path.join(ROOT, 'sources', 'brands', 'werkel', 'fetch_werkel.py')),
    ('Arlight', os.path.join(ROOT, 'sources', 'brands', 'arlight', 'fetch_arlight.py')),
    ('НПК «РЭЛСИБ»', os.path.join(ROOT, 'sources', 'brands', 'relsib', 'fetch_relsib.py')),
    ('Рубеж', os.path.join(ROOT, 'sources', 'brands', 'rubezh', 'fetch_rubezh.py')),
    ('PERCo', os.path.join(ROOT, 'sources', 'brands', 'perco', 'fetch_perco.py')),
    ('Moxa', os.path.join(ROOT, 'sources', 'brands', 'moxa', 'fetch_moxa.py')),
]


def refresh_official_prices():
    py = sys.executable
    ok_list, err_list = [], []
    for name, script in REFRESH_SCRIPTS:
        if not os.path.exists(script):
            print(f'SKIP {name}: не найден {script}')
            continue
        print(f'--- Обновление {name}: {script} ---')
        try:
            r = subprocess.run([py, script], cwd=os.path.dirname(script), timeout=180)
            if r.returncode == 0:
                ok_list.append(name)
            else:
                err_list.append(f'{name} (rc={r.returncode})')
        except Exception as e:
            err_list.append(f'{name} ({e})')
    print(f'Итог загрузки прайсов: OK={ok_list}, ERR={err_list}')
    print('--- Пересборка konfigurator.html ---')
    subprocess.run([py, os.path.join(HERE, 'build.py')], cwd=ROOT, check=True)
    return ok_list, err_list


def export_live_feed():
    if not os.path.exists(HTML_PATH):
        raise FileNotFoundError(HTML_PATH)
    html = open(HTML_PATH, encoding='utf-8').read()
    m = re.search(r'<script type="text/plain" id="data-gz">(.*?)</script>', html, re.S)
    if not m:
        raise RuntimeError('data-gz block not found in konfigurator.html')
    D = json.loads(gzip.decompress(base64.b64decode(m.group(1))).decode('utf-8'))
    ver = D.get('ver') or {}
    now_iso = datetime.datetime.now(datetime.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')
    today_ru = datetime.datetime.now().strftime('%d.%m.%Y')

    prices = {}
    counts = {}
    total_priced = 0
    for it in D['items']:
        p = it.get('p')
        if p is None or p <= 0:
            continue
        b = it['b']
        prices.setdefault(b, {})[it['s']] = round(p, 2) if isinstance(p, float) and not p.is_integer() else int(p)
        counts[b] = counts.get(b, 0) + 1
        total_priced += 1

    feed = {
        'version': ver.get('version', '3.5.0'),
        'date': ver.get('date') or today_ru,
        'updated_at': now_iso,
        'total_priced': total_priced,
        'prices': prices,
    }
    with gzip.open(FEED_PATH, 'wt', encoding='utf-8', compresslevel=9) as f:
        json.dump(feed, f, ensure_ascii=False, separators=(',', ':'))

    brands_meta = {}
    for b, cnt in sorted(counts.items(), key=lambda kv: -kv[1]):
        bname, bsrc = BRAND_SRC.get(b, (b, ''))
        brands_meta[b] = {'name': bname, 'priced': cnt, 'src': bsrc, 'date': ver.get('date') or today_ru}

    meta = {
        'version': ver.get('version', '3.5.0'),
        'date': ver.get('date') or today_ru,
        'updated_at': now_iso,
        'commit': ver.get('commit', 'local'),
        'total_priced': total_priced,
        'feed_file': 'prices_live.json.gz',
        'feed_size_kb': round(os.path.getsize(FEED_PATH) / 1024, 1),
        'brands': brands_meta,
    }
    open(META_PATH, 'w', encoding='utf-8').write(json.dumps(meta, ensure_ascii=False, indent=2) + '\n')
    print(f'Сохранено {META_PATH} и {FEED_PATH} ({meta["feed_size_kb"]} КБ, {total_priced:,} цен)')


def main():
    if '--refresh' in sys.argv:
        refresh_official_prices()
    export_live_feed()


if __name__ == '__main__':
    main()
