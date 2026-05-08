"""
Ethereum Wallet Demo - 以太坊錢包概念演示
==========================================
展示虛擬錢包的核心原理：密鑰對生成、地址推導、簽名驗證
"""
from eth_account import Account
from eth_utils import to_checksum_address

# ============================================
# Step 1: 生成錢包（一對密鑰）
# ============================================
# 這就是「創建錢包」的全部 — 本質上就是生成一個隨機數（私鑰）
account = Account.create()

print("=" * 55)
print("  Ethereum Wallet Demo")
print("=" * 55)

print("\n[Step 1] 生成密鑰對")
print(f"  Private Key (私鑰): {account.key.hex()}")
print(f"  Address (地址):     {account.address}")
print()
print("  私鑰 = 你的密碼，絕對不能洩露")
print("  地址 = 你的賬號，可以公開給別人轉錢給你")

# ============================================
# Step 2: 用私鑰簽名一筆交易（不真的發送）
# ============================================
print("\n[Step 2] 模擬簽署一筆交易")

tx = {
    "to": to_checksum_address("0x742d35Cc6634C0532925a3b844Bc9e7595f2bD18"),
    "value": 100000000000000000,  # 0.1 ETH (單位: wei)
    "gas": 21000,
    "gasPrice": 20000000000,      # 20 Gwei
    "nonce": 0,
    "chainId": 1,                 # Ethereum mainnet
}

signed = account.sign_transaction(tx)

print(f"  From:   {account.address}")
print(f"  To:     {tx['to']}")
print(f"  Amount: 0.1 ETH")
print(f"  Signed: {signed.hash.hex()[:40]}...")
print()
print("  這筆交易已用你的私鑰簽名，但沒有廣播到網絡")
print("  如果廣播出去，全世界的節點都會驗證你的簽名")

# ============================================
# Step 3: 驗證簽名（任何人都能驗證）
# ============================================
print("\n[Step 3] 驗證簽名")

recovered = Account.recover_transaction(signed.raw_transaction)
print(f"  從簽名反推出的地址: {recovered}")
print(f"  和原地址一致嗎？    {recovered == account.address}")
print()
print("  這就是區塊鏈的核心：不需要銀行，數學就能證明「這筆交易是你發的」")

# ============================================
# Summary
# ============================================
print("\n" + "=" * 55)
print("  核心概念總結")
print("=" * 55)
print("""
  1. 錢包 = 一對密鑰（私鑰 + 公鑰/地址）
  2. 私鑰 → 簽名交易（證明「我同意這筆轉賬」）
  3. 公鑰 → 驗證簽名（任何人都能確認「這是他簽的」）
  4. 不需要銀行，不需要中間人
  5. MetaMask、Trust Wallet 等錢包 App 做的事情
     就是幫你保管私鑰 + 提供漂亮的界面

  智���合約在這之上：
  錢包發交易 → 觸發鏈上的合約代碼 → 自動執行邏輯
  （例如：付 ETH → 自動收到 NFT）
""")
