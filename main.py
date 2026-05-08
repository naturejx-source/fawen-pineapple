#!/usr/bin/env python3
"""
發瘟菠蘿 FIRE:// Protocol — 木魚 ID Generator Demo
"""
import time
import random
import json
import os
import sys
import io
from datetime import datetime

if sys.platform == 'win32':
    os.system('chcp 65001 >nul 2>&1')
    sys.stdout = io.TextIOWrapper(sys.stdout.buffer, encoding='utf-8', errors='replace')
    sys.stdin = io.TextIOWrapper(sys.stdin.buffer, encoding='utf-8', errors='replace')

SCRIPT_DIR = os.path.dirname(os.path.abspath(__file__))

BASE32_TABLE = {
    0: '日', 1: '月', 2: '金', 3: '木', 4: '水', 5: '火',
    6: '土', 7: '竹', 8: '戈', 9: '十', 10: '大', 11: '中',
    12: '一', 13: '弓', 14: '人', 15: '心', 16: '手', 17: '口',
    18: '尸', 19: '廿', 20: '山', 21: '女', 22: '田', 23: '難',
    24: '乾', 25: '坤', 26: '震', 27: '巽', 28: '坎', 29: '離',
    30: '艮', 31: '兌',
}

TRIGRAMS = ['乾', '坤', '震', '巽', '坎', '離', '艮', '兌']

TRIGRAM_SYMBOLS = {
    '乾': '☰', '坤': '☷', '震': '☳', '巽': '☴',
    '坎': '☵', '離': '☲', '艮': '☶', '兌': '☱',
}

LIFE_MAP = {
    '乾': '事業', '坤': '屋企', '震': '變動', '巽': '出行',
    '坎': '揾工', '離': '創作', '艮': '等待', '兌': '拍拖',
}

EMOTION_MAP = {
    '乾': '焦躁', '坤': '無感', '震': '驚', '巽': '期待',
    '坎': '難過', '離': '嬲', '艮': '虛無', '兌': '開心',
}

# Fallback words when life×emotion combo not in library
FALLBACK_LIFE = ['揾工', '蛇王', 'OT', '放假', '創作', '等待', '屋企', '拍拖']
FALLBACK_EMOTION = ['開心', '難過', '無感', '虛無', '嬲', '驚', '期待', '焦躁']


def load_json(filename):
    path = os.path.join(SCRIPT_DIR, filename)
    with open(path, 'r', encoding='utf-8') as f:
        return json.load(f)

def meihua_calculate(tap_count, hour, total_interval_ms):
    """梅花易數起卦：固定問題「用戶此刻情緒與需要」"""
    a = tap_count
    b = hour
    c = int(total_interval_ms)

    upper_idx = (a + b) % 8
    lower_idx = (a + b + c) % 8
    moving = (a + b + c) % 6 + 1

    upper_tri = TRIGRAMS[upper_idx]
    lower_tri = TRIGRAMS[lower_idx]
    return upper_tri, lower_tri, moving


def generate_base32_suffix(seed_bytes):
    """用隨機種子生成 BASE32 倉頡後綴"""
    result = []
    for b in seed_bytes[:4]:
        result.append(BASE32_TABLE[b % 32])
    return ''.join(result)


def pick_word(words_data, life, emotion, seed):
    """從詞庫裡選詞，找不到就用最近的組合"""
    if life in words_data and emotion in words_data[life]:
        pool = words_data[life][emotion]
        return pool[seed % len(pool)]

    for fallback_life in FALLBACK_LIFE:
        if fallback_life in words_data:
            for fallback_emo in FALLBACK_EMOTION:
                if fallback_emo in words_data[fallback_life]:
                    pool = words_data[fallback_life][fallback_emo]
                    return pool[seed % len(pool)]
    return f"{life}{emotion}"


def pick_particle(particles_data, trigram_name, seed):
    """從語氣助詞詞庫裡選"""
    if trigram_name in particles_data:
        pool = particles_data[trigram_name]['particles']
        return pool[seed % len(pool)]
    return "咩"


def collect_taps():
    """收集用戶敲擊，返回 (次數, 間隔列表ms)"""
    print()
    print("  ┌─────────────────────────────────┐")
    print("  │                                 │")
    print("  │      ╭───────────╮              │")
    print("  │     ╱ ╲ ╱ ╲ ╱ ╲ ╱╲             │")
    print("  │    │ ╳   ╳   ╳   ╳│             │")
    print("  │    │╱ ╲ ╱ ╲ ╱ ╲ ╱ │             │")
    print("  │     ╲   ╳   ╳   ╱              │")
    print("  │      ╰───────────╯              │")
    print("  │                                 │")
    print("  │      發 瘟 菠 蘿                │")
    print("  │      FIRE:// Protocol           │")
    print("  │                                 │")
    print("  └─────────────────────────────────┘")
    print()
    print("  敲擊菠蘿包（按 Enter 3-7 次，輸入 q 結束）")
    print()

    timestamps = []
    count = 0

    while True:
        try:
            user_input = input("  >> ")
        except (EOFError, KeyboardInterrupt):
            break

        if user_input.strip().lower() == 'q':
            break

        count += 1
        timestamps.append(time.time() * 1000)
        sounds = ['咚', '嘭', '篤', '叩', '噹']
        print(f"     {sounds[count % len(sounds)]}～ ({count})")

        if count >= 7:
            print("  （夠喇夠喇）")
            break

    if count < 3:
        print("  （最少敲 3 下啦...自動補到 3）")
        while count < 3:
            count += 1
            timestamps.append(time.time() * 1000 + random.randint(100, 900))

    intervals = []
    for i in range(1, len(timestamps)):
        intervals.append(timestamps[i] - timestamps[i - 1])

    return count, intervals, timestamps


def show_hexagram_animation(upper, lower):
    """顯示卦象動畫"""
    u_sym = TRIGRAM_SYMBOLS.get(upper, '?')
    l_sym = TRIGRAM_SYMBOLS.get(lower, '?')
    print()
    print("  正在起卦...")
    time.sleep(0.5)
    print()
    print(f"    {u_sym}  {upper}")
    print(f"    {l_sym}  {lower}")
    print("    ══════")
    time.sleep(0.3)


def cjk_ljust(s, width):
    """中文字佔兩格的左對齊"""
    display_len = 0
    for ch in s:
        if '一' <= ch <= '鿿' or '　' <= ch <= '〿' or '＀' <= ch <= '￯' or ch in '☰☷☳☴☵☲☶☱·':
            display_len += 2
        else:
            display_len += 1
    padding = width - display_len
    if padding > 0:
        return s + ' ' * padding
    return s


def show_result(id1, id2, base32_suffix, life, emotion, upper, lower):
    """顯示最終 ID"""
    display_id = f"{id1}{id2}"
    backend_id = f"{id1}·{id2}·{base32_suffix}"
    life_emo = f"生活：{life}  情感：{emotion}"
    gua_line = f"{TRIGRAM_SYMBOLS[upper]} {upper} 上 {TRIGRAM_SYMBOLS[lower]} {lower} 下"

    W = 33
    print()
    print(f"  +{'-' * W}+")
    print(f"  | {cjk_ljust('', W - 2)} |")
    print(f"  |  {cjk_ljust('你的 ID：' + display_id, W - 3)} |")
    print(f"  | {cjk_ljust('', W - 2)} |")
    print(f"  |  {cjk_ljust('後端：' + backend_id, W - 3)} |")
    print(f"  | {cjk_ljust('', W - 2)} |")
    print(f"  |  {cjk_ljust(life_emo, W - 3)} |")
    print(f"  |  {cjk_ljust(gua_line, W - 3)} |")
    print(f"  | {cjk_ljust('', W - 2)} |")
    print(f"  |  [再敲一次]        [就係佢]    |")
    print(f"  | {cjk_ljust('', W - 2)} |")
    print(f"  +{'-' * W}+")
    print()


def main():
    words_data = load_json('words.json')
    particles_data = load_json('particles.json')

    now = datetime.now()
    weekday_names = ['星期一', '星期二', '星期三', '星期四', '星期五', '星期六', '星期日']
    print(f"\n  {now.strftime('%Y-%m-%d')} {weekday_names[now.weekday()]} {now.strftime('%H:%M')}")

    while True:
        tap_count, intervals, timestamps = collect_taps()
        total_interval = sum(intervals) if intervals else random.randint(500, 5000)

        upper, lower, moving = meihua_calculate(tap_count, now.hour, total_interval)
        show_hexagram_animation(upper, lower)

        life = LIFE_MAP[upper]
        emotion = EMOTION_MAP[lower]

        seed_int = int(total_interval * tap_count + now.minute)
        id1 = pick_word(words_data, life, emotion, seed_int)

        particle_tri = upper if moving > 3 else lower
        id2 = pick_particle(particles_data, particle_tri, seed_int + tap_count)

        seed_bytes = []
        raw = int(total_interval) ^ (tap_count * 31) ^ (now.hour * 257) ^ (now.minute * 65537)
        for i in range(4):
            seed_bytes.append((raw >> (i * 8)) & 0xFF)
        base32_suffix = generate_base32_suffix(seed_bytes)

        show_result(id1, id2, base32_suffix, life, emotion, upper, lower)

        choice = input("  再敲？(Enter=再來 / q=收工) ").strip().lower()
        if choice == 'q':
            print("\n  收工。嘿嘿。\n")
            break
        now = datetime.now()


if __name__ == '__main__':
    main()
