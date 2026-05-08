"""
發瘟菠蘿 FIRE:// Protocol — 倉頡編碼器 v2
BASE32: 24 倉頡字根 + 8 八卦
BASE64: 64 卦象
IPFS: 真實 CID 生成
"""
import subprocess
import json
import os
import tempfile
from hashlib import sha3_256

BASE32_CHARS = list("日月金木水火土竹戈十大中一弓人心手口尸廿山女田難") + ["乾","坤","震","巽","坎","離","艮","兌"]
BASE32_ENCODE = {i: ch for i, ch in enumerate(BASE32_CHARS)}
BASE32_DECODE = {ch: i for i, ch in enumerate(BASE32_CHARS)}

HEXAGRAM_64 = ["坤","剝","比","觀","豫","晉","萃","否","謙","艮","蹇","漸","小過","旅","咸","遯","師","蒙","坎","渙","解","未濟","困","訟","升","蠱","井","巽","恆","鼎","大過","姤","復","頤","屯","益","震","噬嗑","隨","無妄","明夷","賁","既濟","家人","豐","離","革","同人","臨","損","節","中孚","歸妹","睽","兌","履","泰","大畜","需","大壯","小畜","大有","夬","乾"]
HEX64_ENCODE = {i: ch for i, ch in enumerate(HEXAGRAM_64)}
HEX64_DECODE = {ch: i for i, ch in enumerate(HEXAGRAM_64)}

def bytes_to_base32_cangjie(data):
    bits = "".join(f"{b:08b}" for b in data)
    while len(bits) % 5 != 0:
        bits += "0"
    return "".join(BASE32_ENCODE[int(bits[i:i+5], 2)] for i in range(0, len(bits), 5))

def base32_cangjie_to_bytes(encoded):
    tokens = [BASE32_DECODE[ch] for ch in encoded if ch in BASE32_DECODE]
    bits = "".join(f"{t:05b}" for t in tokens)
    return bytes(int(bits[i:i+8], 2) for i in range(0, len(bits) - 7, 8))

def bytes_to_base64_hexagram(data):
    bits = "".join(f"{b:08b}" for b in data)
    while len(bits) % 6 != 0:
        bits += "0"
    return "".join(HEX64_ENCODE[int(bits[i:i+6], 2)] for i in range(0, len(bits), 6))

def ipfs_add(content):
    with tempfile.NamedTemporaryFile(mode="w", suffix=".txt", delete=False, encoding="utf-8") as f:
        f.write(content)
        tmp = f.name
    try:
        r = subprocess.run(["ipfs", "add", "-q", tmp], capture_output=True, text=True, timeout=10)
        if r.returncode == 0:
            real_cid = r.stdout.strip()
            h = sha3_256(real_cid.encode()).digest()
            return {"ipfs_cid": real_cid, "cangjie_cid": bytes_to_base32_cangjie(h[:20]), "hexagram_cid": bytes_to_base64_hexagram(h[:18]), "ok": True}
        return {"ok": False, "error": r.stderr.strip()}
    finally:
        os.unlink(tmp)

def ipfs_cat(cid):
    r = subprocess.run(["ipfs", "cat", cid], capture_output=True, text=True, timeout=10)
    return r.stdout if r.returncode == 0 else f"[error] {r.stderr.strip()}"

def ipfs_peer_id():
    r = subprocess.run(["ipfs", "id", "-f", "<id>"], capture_output=True, text=True, timeout=5)
    if r.returncode == 0:
        pid = r.stdout.strip()
        h = sha3_256(pid.encode()).digest()
        return {"raw_peer_id": pid, "cangjie_peer_id": bytes_to_base32_cangjie(h[:20])}
    return None
