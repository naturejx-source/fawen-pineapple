"""
發瘟菠蘿 FIRE:// Protocol — 木魚 IPFS Demo
敲菠蘿包 -> 梅花易數 -> 生成 ID -> 上 IPFS -> 真 CID
"""
import time
import random
import json
import os
from datetime import datetime
from cangjie_codec import (
    bytes_to_base32_cangjie, bytes_to_base64_hexagram,
    ipfs_add, ipfs_cat, ipfs_peer_id, BASE32_CHARS,
    HEXAGRAM_64, HEX64_ENCODE
)
from hashlib import sha3_256

DIR = os.path.dirname(os.path.abspath(__file__))
TRIGRAMS = ["乾","坤","震","巽","坎","離","艮","兌"]
TRI_SYM = {"乾":"☰","坤":"☷","震":"☳","巽":"☴","坎":"☵","離":"☲","艮":"☶","兌":"☱"}
LIFE_MAP = {"乾":"事業","坤":"屋企","震":"變動","巽":"出行","坎":"揾工","離":"創作","艮":"等待","兌":"拍拖"}
EMOTION_MAP = {"乾":"焦躁","坤":"無感","震":"驚","巽":"期待","坎":"難過","離":"嬲","艮":"虛無","兌":"開心"}

def load_json(name):
    with open(os.path.join(DIR, name), "r", encoding="utf-8") as f:
        return json.load(f)

def meihua(taps, hour, ms):
    a, b, c = taps, hour, int(ms)
    return TRIGRAMS[(a+b)%8], TRIGRAMS[(a+b+c)%8], (a+b+c)%6+1

def collect_taps():
    print("\n  敲擊菠蘿包（按 Enter 3-7 次，q 結束）\n")
    ts, n = [], 0
    while True:
        try:
            x = input("  >> ")
        except (EOFError, KeyboardInterrupt):
            break
        if x.strip().lower() == "q":
            break
        n += 1
        ts.append(time.time()*1000)
        sounds = ["咚","嘭","篤","叩","噹"]
        print(f"     {sounds[n%len(sounds)]}~ ({n})")
        if n >= 7:
            print("  （夠喇）")
            break
    while n < 3:
        n += 1
        ts.append(time.time()*1000 + random.randint(100,900))
    intervals = [ts[i]-ts[i-1] for i in range(1, len(ts))]
    return n, intervals

def main():
    words = load_json("words.json")
    particles = load_json("particles.json")

    print("=" * 55)
    print("  發瘟菠蘿 FIRE:// Protocol v2")
    print("  IPFS + 梅花易數 + 倉頡 BASE32 + 卦象 BASE64")
    print("=" * 55)

    peer = ipfs_peer_id()
    if peer:
        print(f"\n  IPFS Peer ID:  {peer['raw_peer_id'][:20]}...")
        print(f"  倉頡 Peer ID:  {peer['cangjie_peer_id'][:20]}...")
    else:
        print("\n  [!] IPFS daemon 未啟動，請先跑 ipfs daemon &")

    now = datetime.now()
    wk = ["一","二","三","四","五","六","日"]
    print(f"\n  {now.strftime('%Y-%m-%d')} 星期{wk[now.weekday()]} {now.strftime('%H:%M')}")

    while True:
        taps, intervals = collect_taps()
        total_ms = sum(intervals) if intervals else random.randint(500,5000)
        upper, lower, moving = meihua(taps, now.hour, total_ms)

        life = LIFE_MAP[upper]
        emotion = EMOTION_MAP[lower]
        seed = int(total_ms * taps + now.minute)

        if life in words and emotion in words[life]:
            pool = words[life][emotion]
            id1 = pool[seed % len(pool)]
        else:
            id1 = f"{life}{emotion}"

        ptri = upper if moving > 3 else lower
        plist = particles.get(ptri, {}).get("particles", ["咩"])
        id2 = plist[(seed + taps) % len(plist)]

        raw = int(total_ms) ^ (taps*31) ^ (now.hour*257) ^ (now.minute*65537)
        suffix_bytes = bytes([(raw >> (i*8)) & 0xFF for i in range(4)])
        base32_suffix = bytes_to_base32_cangjie(suffix_bytes)

        display_id = f"{id1}{id2}"
        backend_id = f"{id1}·{id2}·{base32_suffix}"

        print(f"\n  正在起卦...")
        time.sleep(0.3)
        print(f"    {TRI_SYM[upper]} {upper}  上")
        print(f"    {TRI_SYM[lower]} {lower}  下")
        print(f"    ══════")

        print(f"\n  你的 ID：{display_id}")
        print(f"  後端：  {backend_id}")
        print(f"  生活：{life}  情感：{emotion}")

        # === IPFS 上鏈 ===
        print(f"\n  正在上傳 IPFS...")
        id_data = json.dumps({
            "display": display_id,
            "backend": backend_id,
            "life": life,
            "emotion": emotion,
            "upper": upper,
            "lower": lower,
            "moving": moving,
            "taps": taps,
            "time": now.isoformat(),
        }, ensure_ascii=False)

        result = ipfs_add(id_data)
        if result["ok"]:
            print(f"  IPFS CID:    {result['ipfs_cid']}")
            print(f"  倉頡 CID:    {result['cangjie_cid'][:24]}...")
            print(f"  卦象 CID:    {result['hexagram_cid'][:12]}...")

            # 驗證：從 IPFS 讀回來
            verify = ipfs_cat(result["ipfs_cid"])
            v = json.loads(verify)
            match = "OK" if v["display"] == display_id else "FAIL"
            print(f"  IPFS 驗證:   {match}")
        else:
            print(f"  IPFS 失敗:   {result.get(error,unknown)}")

        print()
        choice = input("  再敲？(Enter=再來 / q=收工) ").strip().lower()
        if choice == "q":
            print("\n  收工。嘿嘿。\n")
            break
        now = datetime.now()

if __name__ == "__main__":
    main()
