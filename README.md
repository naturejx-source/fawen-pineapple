# FIRE:// Protocol (發瘟菠蘿)

> **Cultural Cryptography meets Privacy-Preserving DAO on Midnight Network**
>
> Cangjie Base32 | Meihua Divination IDs | Cancer Metastasis Encryption | VDF Time Capsules | Compact ZK Circuits

**Looking for teammates!** See [Team](#looking-for-team) below.

---

## What is FIRE://?

FIRE:// is a privacy-preserving DAO built for the **Midnight Network**. Instead of opaque hex hashes and random wallet addresses, FIRE:// encodes all cryptographic primitives through traditional Chinese cultural systems — Cangjie radicals, I Ching hexagrams, Meihua divination, and Hong Kong Cantonese vernacular.

Your wallet address looks like `凍檸茶·走冰·菠蘿油·加底·叉燒·埋單`.
Your peer ID might be `CV石沉大海咩` (my resume sank to the ocean floor, huh).

**This is not cosmetic localization.** The cultural systems are structurally integrated into the cryptographic design — divination drives ID generation, Cangjie decomposition drives address encoding, and the entire UX speaks Hong Kong Cantonese natively.

---

## Architecture

```
┌──────────────────────────────────────────────────┐
│              FIRE:// Desktop DAPP                 │
│               Tauri 2.x (Rust)                    │
├──────────────┬───────────────────────────────────┤
│  Frontend    │  5-page SPA (O · D · A · ! · !!)  │
│  (HTML/JS)   │  Pineapple Bun Wall → VOID Stars  │
│              │  → NFT Market → Tea Wallet → Fish  │
├──────────────┼───────────────────────────────────┤
│  Backend     │  15 Tauri invoke commands          │
│  (Rust)      │  Wallet · Sign · Address · Meihua  │
├──────────────┴───────────────────────────────────┤
│              4 Rust Crates                        │
│                                                   │
│  fire-codec     Cangjie Base32 + I Ching Base64   │
│  fire-meihua    Meihua Divination ID Generator    │
│  fire-particle  Cancer Metastasis Encryption      │
│  fire-vdf       VDF Time Capsules (up to 50 yrs)  │
├───────────────────────────────────────────────────┤
│  Midnight Network — Compact Smart Contract        │
│  9 ZK Circuits: register · submitPost · voteTruth │
│  mintNFT · listNFT · delistNFT · buyNFT          │
│  openBoard · closeBoard                           │
└───────────────────────────────────────────────────┘
```

### Pages

| Nav | Page | Description |
|-----|------|-------------|
| **O** | 講乜嘢 (What to Talk) | DAO bulletin board. Post truths, drag pineapple buns to mint NFTs. Jelly physics drag with DUANG bounce-back. |
| **D** | VOID Starfield | Black sky with golden stars. Tap a star → Web3 knowledge popup (IPFS, ZK, P2P, encryption, DAO, Midnight, Cangjie, VDF). HK privacy slang drifts in background. |
| **A** | 閃甘先!! (NFT) | NFT marketplace. List, delist, buy minted truths. |
| **!** | 牛馬幣 (NiuMa Coin) | Tea-restaurant-themed cold wallet. Boss dialogue guides you. Pick Cantonese words → Cangjie radical decomposition → scrambled unique address. English→Cantonese transliteration supported (strawberry→士多啤梨). |
| **!!** | 臭海魚樹洞 (Stinky Fish Treehouse) | Blue sky + pink ocean waves. Tide recedes → stinky fish appears. Click for worker-burnout self-deprecating HK slang. Rapid clicks trigger toxic roast mode. |

---

## What's Novel

### 1. Meihua Divination ID Generator (`fire-meihua`)

Uses Song Dynasty Plum Blossom Numerology as a **deterministic ID generation algorithm**:

```
Tap count + Hour + Milliseconds
  → Upper trigram (life domain: 事業/屋企/拍拖...)
  → Lower trigram (emotion: 焦躁/開心/虛無...)
  → Life × Emotion matrix → Cantonese phrase
  → "CV石沉大海咩" (my resume sank, huh)
```

IDs encode life context and emotional tone in colloquial Cantonese. Not random strings with labels — the divination process itself generates meaningful identity.

### 2. Cancer Metastasis Encryption (`fire-particle`)

A defensive secret-sharing scheme inspired by cancer cell behavior:

- Data is split into 3 particles via XOR secret sharing
- When an attacker compromises a particle → it becomes a **decoy** filled with random garbage
- Surviving particles trigger **metastasis**: spawn new particles, re-share the secret across a larger network
- **The network grows stronger under attack**, not weaker
- After N attacks: attacker has N decoys of garbage; real secret lives in N+3 particles

### 3. Cangjie/I Ching Encoding Layer (`fire-codec`)

| System | Alphabet | Size |
|--------|----------|------|
| Cangjie Base32 | 24 radicals (日月金木水火土竹戈十大中一弓人心手口尸廿山女田難) + 8 trigrams (乾坤震巽坎離艮兌) | 32 |
| Hexagram Base64 | 64 I Ching hexagram names (坤→乾) | 64 |
| Cantwords | 256 HK Cantonese words (tea restaurant themed) | 256 |

Content hashes become readable Chinese. Wallet addresses become Cantonese phrases.

### 4. VDF Time Capsules (`fire-vdf`)

Sequential SHA3-256 hash chains — inherently non-parallelizable:

- 1,000,000 iterations per year of lock
- Maximum 50-year lock duration
- Locked data is indistinguishable from random noise
- No shortcut exists: you must compute every hash in sequence

---

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Desktop App | Tauri 2.x (Rust backend + WebView frontend) |
| Smart Contract | Midnight Network / Compact language |
| Hashing | SHA3-256 |
| Secret Sharing | XOR-based with reactive metastasis |
| Time Lock | VDF (sequential hash chains) |
| Encoding | Custom Base32 (Cangjie) / Base64 (I Ching) |
| Identity | Meihua Yishu deterministic divination |
| Language | Rust, HTML/CSS/JS |

---

## Quick Start

```bash
# Prerequisites: Rust toolchain + Tauri CLI
# https://tauri.app/start/prerequisites/

# Clone
git clone https://github.com/naturejx-source/fawen-pineapple.git
cd fawen-pineapple

# Run the desktop app
cd fire-tauri/src-tauri
cargo tauri dev
```

The app opens as a desktop window. Tap the pineapple bun 5+ times to enter.

---

## Project Structure

```
fawen-pineapple/
├── fire-codec/          # Cangjie Base32, I Ching Base64, SHA3 CID
│   └── src/lib.rs
├── fire-meihua/         # Meihua divination ID generator
│   ├── src/lib.rs
│   ├── words.json       # Life × Emotion → Cantonese phrases
│   └── particles.json   # Trigram → sentence-final particles
├── fire-particle/       # Cancer metastasis encryption
│   └── src/lib.rs
├── fire-vdf/            # VDF time capsule (50-year lock)
│   └── src/lib.rs
├── fire-tauri/          # Tauri 2.x desktop app
│   ├── dist/
│   │   └── index.html   # All-in-one frontend (5 pages)
│   └── src-tauri/
│       ├── src/
│       │   ├── lib.rs       # 15 Tauri commands
│       │   ├── wordlist.rs  # 256 Cantwords + Cangjie tables
│       │   └── main.rs      # Entry point
│       ├── Cargo.toml
│       └── tauri.conf.json
├── cangjie_codec.py     # Python prototype (original)
├── words.json           # Cantonese word library
├── particles.json       # Cantonese particles library
└── README.md
```

---

## Midnight Integration

The Pineapple DAO smart contract uses **9 Compact ZK circuits**:

| Circuit | What it does |
|---------|-------------|
| `register` | Register as DAO member (ZK: identity hidden) |
| `submitPost` | Submit a truth hash (ZK: content hidden) |
| `voteTruth` | Vote on a post (ZK: voter hidden) |
| `mintNFT` | Mint NFT from voted truth |
| `listNFT` | List NFT for sale |
| `delistNFT` | Remove NFT from sale |
| `buyNFT` | Purchase listed NFT |
| `openBoard` | Admin: open the board |
| `closeBoard` | Admin: close the board |

All operations are privacy-preserving: the chain only sees "someone did something", never who or what.

---

## Looking for Team

**We need teammates for the [Midnight Hackathon 2026](https://midnight-hackathon-2026.devpost.com/)!**

We have a working Tauri desktop app with 4 custom Rust crates. Looking for:

- **Compact/ZK Developers** — Help write and deploy the Pineapple DAO contract on Midnight mainnet
- **Frontend/UI Designers** — Polish the 5-page interface, animations, and mobile responsiveness
- **Rust/Systems Developers** — Integrate Iroh P2P, improve particle encryption, optimize VDF
- **Anyone passionate about privacy + cultural computing**

**What we bring**: Working code, unique cultural-crypto concept, bilingual (EN/粵語) content, clear architecture.

**Contact**: Open an issue or reach out on Devpost.

---

## 搵隊友！

**我哋需要隊友參加 [Midnight Hackathon 2026](https://midnight-hackathon-2026.devpost.com/)！**

已有可運行嘅 Tauri 桌面應用 + 4個自研 Rust crate。搵緊：

- **Compact/ZK 開發者** — 幫手寫同部署菠蘿 DAO 合約到 Midnight 主網
- **前端/UI 設計師** — 打磨5頁界面、動畫、響應式設計
- **Rust/系統開發者** — 整合 Iroh P2P、改進粒子加密、優化 VDF
- **對隱私+文化計算有興趣嘅人**

**我哋有咩**：可運行代碼、獨特文化密碼學概念、雙語內容、清晰架構。

---

## Author

**WU, JINXIA (Rucia Woo)** — BSc Software Engineering | Cultural Computing | Web3 | HK

## License

Copyright (C) 2024-2026 WU, JINXIA (Rucia Woo)

This project is licensed under the **GNU Affero General Public License v3.0 (AGPL-3.0)**.

You are free to use, modify, and distribute this software under the terms of the AGPL-3.0.
If you deploy a modified version as a network service, you MUST make the source code available.

See [LICENSE](./LICENSE) for full terms.

Creative content (word libraries, cultural references, UI text) is additionally protected under
**CC BY-NC-SA 4.0** — commercial use of the cultural/linguistic content requires written permission.
