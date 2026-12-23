#!/usr/bin/env python3
"""КЭАЗ: цены и статусы карточек (keaz.ru) из встроенного JSON карточки (ng-init = product).

Вход:  sitemap_0.xml / sitemap_1.xml в KEAZ_WORK/raw (как для crawl_catalog.py)
Выход: KEAZ_WORK/prices.jsonl — {id, base, price, deleted, close, replace, article}
  base    — базовая цена, ₽ (basePriceNotFormatted), None если цены нет;
  price   — цена со скидкой для сайта (если есть), иначе None;
  deleted — isDeleted (снят с сайта);
  close   — close.isClose («Узнать цену», цена по запросу);
  replace — id товара-замены (productReplace), если указан.
Запуск возобновляем. Ошибки — в prices_errors.txt.
"""
import concurrent.futures as cf
import html
import json
import os
import re
import sys
import threading
import time
import urllib.request

WORK = os.environ.get('KEAZ_WORK', '/home/user/sources/keaz')
RAW = os.path.join(WORK, 'raw')
OUT = os.path.join(WORK, 'prices.jsonl')
ERR = os.path.join(WORK, 'prices_errors.txt')
WORKERS = int(os.environ.get('KEAZ_WORKERS', '8'))
UA = 'Mozilla/5.0 (compatible; configurator-catalog-sync/1.0)'


def product_json(s):
    k = 0
    while True:
        k = s.find('ng-init="', k)
        if k < 0:
            return None
        j = k + len('ng-init="')
        e = s.find('"', j)
        body = html.unescape(s[j:e]).strip()
        k = e
        if body.startswith('product = '):
            obj, _ = json.JSONDecoder().raw_decode(body[len('product = '):])
            return obj


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return None


def fetch(pid):
    last = None
    for attempt in range(5):
        try:
            req = urllib.request.Request(f'https://keaz.ru/catalog/product/{pid}', headers={'User-Agent': UA})
            with urllib.request.urlopen(req, timeout=60) as r:
                return r.read().decode('utf-8', 'replace')
        except Exception as e:
            last = e
            time.sleep(3 * (attempt + 1))
    raise last


def main():
    ids = []
    for f in ('sitemap_0.xml', 'sitemap_1.xml'):
        for u in re.findall(r'<loc>(https://keaz\.ru/catalog/product/\d+)</loc>',
                            open(os.path.join(RAW, f), encoding='utf-8').read()):
            ids.append(u.rsplit('/', 1)[1])
    ids = sorted(set(ids), key=int)
    done = set()
    if os.path.exists(OUT):
        for line in open(OUT, encoding='utf-8'):
            try:
                done.add(json.loads(line)['id'])
            except Exception:
                pass
    todo = [i for i in ids if i not in done]
    print(f'всего {len(ids)}, уже есть {len(done)}, осталось {len(todo)}', flush=True)
    lock = threading.Lock()
    n = 0
    with open(OUT, 'a', encoding='utf-8') as out, open(ERR, 'a', encoding='utf-8') as err:
        def work(pid):
            p = product_json(fetch(pid))
            if p is None:
                raise RuntimeError('нет product-json')
            pr = p.get('price') or [None, None]
            rep = p.get('productReplace') or {}
            return dict(id=pid, article=str(p.get('article') or ''),
                        base=num(p.get('basePriceNotFormatted')), price=num(pr[1]) if len(pr) > 1 else None,
                        deleted=bool(p.get('isDeleted')), close=bool((p.get('close') or {}).get('isClose')),
                        replace=str(rep.get('id')) if isinstance(rep, dict) and rep.get('id') else None)
        with cf.ThreadPoolExecutor(WORKERS) as ex:
            futs = {ex.submit(work, pid): pid for pid in todo}
            for fu in cf.as_completed(futs):
                pid = futs[fu]
                try:
                    rec = fu.result()
                    with lock:
                        out.write(json.dumps(rec, ensure_ascii=False) + '\n')
                        out.flush()
                except Exception as e:
                    with lock:
                        err.write(f'{pid}\t{e}\n')
                        err.flush()
                with lock:
                    n += 1
                    if n % 500 == 0:
                        print(f'готово {n}/{len(todo)}', flush=True)
    print('готово', flush=True)


if __name__ == '__main__':
    sys.exit(main())
