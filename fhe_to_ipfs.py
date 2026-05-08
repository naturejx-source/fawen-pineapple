import os
import subprocess
from concrete import fhe

# --- 1. FHE 加密过程 ---
def add_logic(x, y): return x + y
# 编译：明确告诉它我们要处理两个加密参数
compiler = fhe.Compiler(add_logic, {"x": "encrypted", "y": "encrypted"})
circuit = compiler.compile([(3, 5)])

# 【修正处】：必须同时加密两个数字，或者给两个输入
print("🔒 步骤 1: 正在加密数据 (3 和 5)...")
encrypted_x, encrypted_y = circuit.encrypt(3, 5)

# 我们把其中一个加密结果序列化存为文件
with open("secret_data.bin", "wb") as f:
    f.write(encrypted_x.serialize())
print("✅ 文件 secret_data.bin 已生成 (这是数字 3 的加密乱码)")

# --- 2. IPFS 联动过程 ---
print("📡 步骤 2: 正在将加密文件上传至窗口 1 的 IPFS...")
try:
    # 确保窗口 1 的 ipfs daemon 在运行
    result = subprocess.run(["ipfs", "add", "secret_data.bin"], capture_output=True, text=True)
    if result.returncode == 0:
        cid = result.stdout.split()[1] # 提取 CID
        print(f"🚀 成功! 加密数据已进入全球 P2P 网络。")
        print(f"🔗 CID: {cid}")
        print(f"💡 联动成功：你刚刚用 FHE 锁住了数据，并用 IPFS 把它发向了全世界。")
    else:
        print("❌ IPFS 上传失败，请检查窗口 1 是否开启了 ipfs daemon")
except Exception as e:
    print(f"❌ 运行出错: {e}")
