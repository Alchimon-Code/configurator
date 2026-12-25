# -*- coding: utf-8 -*-
"""Утилита защиты целостности, прав NTFS и режима автора для konfigurator.html.

Использование:
  py -3 configurator/protect_build.py --set-password          # задать пароль автора (PBKDF2-SHA256) и пересобрать
  py -3 configurator/protect_build.py --clear-password        # отключить пароль автора и пересобрать
  py -3 configurator/protect_build.py --lock [путь]           # Read-Only (+R) + создать .sha256 файл
  py -3 configurator/protect_build.py --lock-ntfs [путь]      # реальные права NTFS (владелец: F, остальные: только чтение RX)
  py -3 configurator/protect_build.py --unlock-ntfs [путь]    # снять Read-Only и сбросить NTFS-ограничения
  py -3 configurator/protect_build.py --verify [путь]         # проверить SHA-256 и печать seal_mac против version.json
"""
import argparse
import getpass
import hashlib
import json
import os
import re
import secrets
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, '..'))
OWNER_FILE = os.path.join(ROOT, '.konfig_owner.json')
HTML_PATH = os.path.join(HERE, 'konfigurator.html')
VER_PATH = os.path.join(HERE, 'version.json')
ITERATIONS = 120000


def derive_hash(password, salt_hex):
    return hashlib.pbkdf2_hmac('sha256', password.encode('utf-8'), bytes.fromhex(salt_hex), ITERATIONS).hex()


def _write_sha_sidecar(target):
    data = open(target, 'rb').read()
    fsha = hashlib.sha256(data).hexdigest()
    sha_file = target + '.sha256'
    with open(sha_file, 'w', encoding='utf-8') as f:
        f.write(f'{fsha}  {os.path.basename(target)}\n')
    print(f'Записан {sha_file}: {fsha}')
    return fsha


def cmd_set_password(owner):
    pwd = os.environ.get('KONFIG_OWNER_PASS') or ''
    if not pwd:
        pwd = getpass.getpass('Введите новый пароль автора: ')
        pwd2 = getpass.getpass('Повторите пароль: ')
        if pwd != pwd2:
            print('ОШИБКА: пароли не совпадают.', file=sys.stderr)
            return 1
    if len(pwd) < 6:
        print('ОШИБКА: пароль должен быть не короче 6 символов.', file=sys.stderr)
        return 1
    salt = secrets.token_hex(16)
    rec = {
        'owner': owner or 'Alchimon-Code',
        'salt': salt,
        'pass_hash': derive_hash(pwd, salt),
        'iterations': ITERATIONS,
    }
    with open(OWNER_FILE, 'w', encoding='utf-8') as f:
        json.dump(rec, f, ensure_ascii=False, indent=2)
    print(f'Сохранены параметры автора (без открытого пароля) в {OWNER_FILE}')
    subprocess.run([sys.executable, os.path.join(HERE, 'build.py')], cwd=ROOT, check=True)
    subprocess.run([sys.executable, os.path.join(HERE, 'update_prices.py')], cwd=ROOT, check=True)
    print('Готово: konfigurator.html запечатан и защищён паролем автора.')
    return 0


def cmd_clear_password():
    if os.path.exists(OWNER_FILE):
        os.remove(OWNER_FILE)
        print(f'Удалён {OWNER_FILE}')
    else:
        print('Файл пароля автора отсутствует.')
    subprocess.run([sys.executable, os.path.join(HERE, 'build.py')], cwd=ROOT, check=True)
    subprocess.run([sys.executable, os.path.join(HERE, 'update_prices.py')], cwd=ROOT, check=True)
    print('Готово: пароль автора отключён, проверка целостности SHA-256 остаётся активной.')
    return 0


def cmd_lock(path):
    target = path or HTML_PATH
    if not os.path.exists(target):
        print(f'Не найден {target}', file=sys.stderr)
        return 1
    _write_sha_sidecar(target)
    if os.name == 'nt':
        r = subprocess.run(['attrib', '+R', target], capture_output=True, text=True)
        if r.returncode == 0:
            print(f'Установлен атрибут Read-Only (+R) на {target} (снять: attrib -R "{target}").')
        else:
            print('Предупреждение attrib:', r.stderr or r.stdout)
    else:
        os.chmod(target, 0o444)
        print(f'Установлены права 0444 (только чтение) на {target}.')
    return 0


def cmd_lock_ntfs(path):
    target = os.path.abspath(path or HTML_PATH)
    if not os.path.exists(target):
        print(f'Не найден {target}', file=sys.stderr)
        return 1
    _write_sha_sidecar(target)
    if os.name != 'nt':
        os.chmod(target, 0o444)
        print(f'POSIX: установлены права 0444 (только чтение) на {target}.')
        return 0
    subprocess.run(['attrib', '+R', target], capture_output=True, text=True)
    # Определяем текущего пользователя через whoami (DOMAIN\User или PC\User)
    me = os.environ.get('USERNAME') or ''
    try:
        wm = subprocess.run(['whoami'], capture_output=True, text=True, check=True)
        if wm.stdout.strip():
            me = wm.stdout.strip()
    except Exception:
        pass
    # Универсальные SID Windows:
    #   *S-1-5-18     = SYSTEM (F)
    #   *S-1-5-32-544 = Administrators (F)
    #   *S-1-5-32-545 = Users (RX — только чтение и запуск)
    #   *S-1-1-0      = Everyone (RX — только чтение и запуск)
    cmd = ['icacls', target, '/inheritance:r', '/grant:r',
           f'{me}:F', '*S-1-5-18:F', '*S-1-5-32-544:F', '*S-1-5-32-545:RX', '*S-1-1-0:RX']
    r = subprocess.run(cmd, capture_output=True, text=True)
    if r.returncode != 0:
        print('ОШИБКА icacls:', r.stderr or r.stdout, file=sys.stderr)
        return r.returncode
    print(f'OK: установлены права NTFS на {target}:')
    print(f'  Полный доступ (F): {me}, SYSTEM, Администраторы')
    print('  Только чтение (RX): Пользователи (Users), Все (Everyone)')
    print('  Для снятия перед обновлением: py -3 configurator/protect_build.py --unlock-ntfs')
    return 0


def cmd_unlock_ntfs(path):
    target = os.path.abspath(path or HTML_PATH)
    if not os.path.exists(target):
        print(f'Не найден {target}', file=sys.stderr)
        return 1
    if os.name != 'nt':
        os.chmod(target, 0o644)
        print(f'POSIX: установлены права 0644 на {target}.')
        return 0
    subprocess.run(['attrib', '-R', target], capture_output=True, text=True)
    r = subprocess.run(['icacls', target, '/reset'], capture_output=True, text=True)
    if r.returncode != 0:
        print('ОШИБКА icacls /reset:', r.stderr or r.stdout, file=sys.stderr)
        return r.returncode
    print(f'OK: права NTFS и Read-Only сброшены на {target}.')
    return 0


def cmd_verify(path):
    target = path or HTML_PATH
    if not os.path.exists(target):
        print(f'FAIL: файл не найден: {target}', file=sys.stderr)
        return 1
    if not os.path.exists(VER_PATH):
        print(f'FAIL: не найден {VER_PATH}', file=sys.stderr)
        return 1
    ver = json.load(open(VER_PATH, encoding='utf-8'))
    raw = open(target, 'rb').read()
    txt = raw.decode('utf-8', 'replace')
    file_sha = hashlib.sha256(raw).hexdigest()

    m_data = re.search(r'<script type="text/plain" id="data-gz">(.*?)</script>', txt, re.S)
    m_code = re.search(r'<script type="text/plain" id="app-gz">(.*?)</script>', txt, re.S)
    m_plain = re.search(r'<script id="app-code">(.*?)</script>', txt, re.S)
    m_seal = re.search(r'<script type="application/json" id="seal-meta">(.*?)</script>', txt, re.S)
    code_match = m_code or m_plain
    if not (m_data and code_match and m_seal):
        print('FAIL: отсутствуют маркеры целостности (#data-gz / #app-gz / #seal-meta).', file=sys.stderr)
        return 1

    data_sha = hashlib.sha256(m_data.group(1).strip().encode('utf-8')).hexdigest()
    code_sha = hashlib.sha256((m_code.group(1).strip() if m_code else m_plain.group(1)).encode('utf-8')).hexdigest()
    seal = json.loads(m_seal.group(1))
    mac_expected = hashlib.sha256(
        f'{data_sha}|{code_sha}|{seal.get("pass_hash", "")}|{seal.get("owner", "")}'.encode('utf-8')
    ).hexdigest()
    mac_ok = (not seal.get('seal_mac')) or (seal.get('seal_mac') == mac_expected)

    ok_seal = (data_sha == seal.get('data_sha')) and (code_sha == seal.get('code_sha')) and mac_ok
    ok_ver = (
        file_sha == ver.get('file_sha256')
        and data_sha == ver.get('data_sha')
        and code_sha == ver.get('code_sha')
    )
    print(f'Файл:       {target}')
    print(f'Версия:     v{ver.get("version")} (автор: {seal.get("owner", "?")}, locked={seal.get("locked")})')
    print(f'file_sha:   {file_sha[:16]}…  (ожид.: {str(ver.get("file_sha256",""))[:16]}…)')
    print(f'data_sha:   {data_sha[:16]}…  (seal={data_sha == seal.get("data_sha")})')
    print(f'code_sha:   {code_sha[:16]}…  (seal={code_sha == seal.get("code_sha")}, packed={bool(m_code)})')
    print(f'seal_mac:   {mac_ok}')
    if ok_seal and ok_ver:
        print('OK: официальная сборка, целостность SHA-256 и seal_mac подтверждены.')
        return 0
    print('FAIL: файл был изменён или не соответствует version.json!', file=sys.stderr)
    return 1


def main():
    ap = argparse.ArgumentParser(description='Защита целостности, прав NTFS и режима автора для konfigurator.html')
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument('--set-password', action='store_true', help='Задать пароль автора (PBKDF2-SHA256)')
    g.add_argument('--clear-password', action='store_true', help='Удалить пароль автора')
    g.add_argument('--lock', nargs='?', const=HTML_PATH, metavar='PATH', help='Установить Read-Only и создать .sha256')
    g.add_argument('--lock-ntfs', nargs='?', const=HTML_PATH, metavar='PATH', help='Установить права NTFS (владелец: F, остальные: RX)')
    g.add_argument('--unlock-ntfs', nargs='?', const=HTML_PATH, metavar='PATH', help='Сбросить права NTFS и Read-Only')
    g.add_argument('--verify', nargs='?', const=HTML_PATH, metavar='PATH', help='Проверить целостность файла')
    ap.add_argument('--owner', default='Alchimon-Code', help='Имя владельца/автора')
    args = ap.parse_args()
    if args.set_password:
        sys.exit(cmd_set_password(args.owner))
    if args.clear_password:
        sys.exit(cmd_clear_password())
    if args.lock is not None:
        sys.exit(cmd_lock(args.lock))
    if args.lock_ntfs is not None:
        sys.exit(cmd_lock_ntfs(args.lock_ntfs))
    if args.unlock_ntfs is not None:
        sys.exit(cmd_unlock_ntfs(args.unlock_ntfs))
    sys.exit(cmd_verify(args.verify))


if __name__ == '__main__':
    main()
