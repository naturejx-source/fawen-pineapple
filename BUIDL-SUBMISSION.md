# FIRE:// Protocol — DoraHacks BUIDL Submission Draft

## Project Name
FIRE:// Protocol — Cultural Cryptography meets Privacy DAO

## Tagline (1 sentence)
A privacy-preserving DAO that encodes cryptographic primitives through traditional Chinese cultural systems — your wallet address is Cantonese, your ID is divination, and your secrets grow stronger under attack.

## Short Description (2-3 sentences)
FIRE:// is a privacy-first DAO built on Midnight Network where all cryptographic primitives are structurally integrated with Chinese cultural systems. Wallet addresses read like Cantonese tea-restaurant orders, identities are generated through Song Dynasty plum blossom divination, and data is protected by cancer-metastasis-inspired encryption that grows stronger when attacked. Built with 4 custom Rust crates, a Tauri 2.x desktop app, and 9 ZK circuits.

## Long Description (Markdown)

### What is FIRE://?

FIRE:// (發瘟菠蘿) is a cultural cryptography protocol that replaces opaque hex hashes with culturally meaningful encodings:

- **Cangjie Base32**: 24 Chinese radicals + 8 trigrams encode content hashes
- **I Ching Base64**: 64 hexagram names encode data
- **Cantwords-256**: 256 Hong Kong Cantonese words form wallet addresses like `凍檸茶·走冰·菠蘿油·加底·叉燒·埋單`

This is not cosmetic localization — the cultural systems are structurally integrated into the cryptographic design.

### Architecture

```
┌─────────────────────────────────────────────┐
│          FIRE:// Desktop DAPP               │
│           Tauri 2.x (Rust)                  │
├──────────┬──────────────────────────────────┤
│ Frontend │ 5-page SPA: D·A·O·!·!!          │
│ (HTML/JS)│ DAO Board → NFT → Wallet → Fish │
├──────────┼──────────────────────────────────┤
│ Backend  │ 15 Tauri invoke commands         │
│ (Rust)   │ Wallet · Sign · Meihua · VDF    │
├──────────┴──────────────────────────────────┤
│          4 Custom Rust Crates               │
│  fire-codec    Cangjie Base32 / I Ching 64  │
│  fire-meihua   Divination ID Generator      │
│  fire-particle Cancer Metastasis Encryption  │
│  fire-vdf      VDF Time Capsules (50 yrs)   │
├─────────────────────────────────────────────┤
│  Neo4j Graph Database                       │
│  315 words × 64 emotion pools × 8 trigrams  │
├─────────────────────────────────────────────┤
│  Target: Midnight Network (9 ZK Circuits)   │
│  Multi-chain ready (Mantle EVM planned)     │
└─────────────────────────────────────────────┘
```

### What Makes It Novel

**1. Meihua Divination ID Generator**
Uses Song Dynasty numerology as a deterministic ID algorithm. Tap count + time → trigrams → life domain × emotion → Cantonese identity like "CV石沉大海咩".

**2. Cancer Metastasis Encryption**
A defensive secret-sharing scheme inspired by cancer biology. When attacked, compromised particles become decoys filled with garbage. Surviving particles multiply and re-share the secret. The network grows stronger under attack.

**3. VDF Time Capsules**
Lock data for up to 50 years using sequential SHA3-256 chains. No shortcut exists — you must compute every hash. Locked data is indistinguishable from noise.

**4. Neo4j Knowledge Graph**
The entire Cantonese word library (8 life domains × 8 emotions × 5 phrases = 320 words) lives in a graph database, enabling semantic word traversal, fish NFT generation, and AI-powered language exploration.

### AI Integration

- **傷官 Agent**: A contrarian-thinking AI persona (Ollama/llama3) that challenges DAO proposals before votes — serving as an AI governance auditor
- **Fish Personas**: 臭海魚 (emotional dumping ground) + 香海魚 (bold free speech) → generate unique 港魚 NFTs with hybrid language personalities

### Multi-Chain Strategy

| Layer | Chain | Purpose |
|-------|-------|---------|
| Privacy DAO | Midnight | ZK circuits, hidden voting, private identity |
| Public NFT/Token | Mantle (planned) | NFT marketplace, public token, AI agent interaction |
| Data | IPFS + Neo4j | Decentralized content storage + graph queries |
| AI | Local Ollama | 傷官 agent, fish personas (never on-chain) |

### Tech Stack

Rust, Tauri 2.x, SHA3-256, XOR Secret Sharing, VDF, Neo4j, IPFS, Ollama, Midnight Compact, Solidity (planned for Mantle)

### Proof of Existence

All code is timestamped via OpenTimestamps (anchored to Bitcoin blockchain) as of 2026-05-20.

### License

- Code: AGPL-3.0
- Creative Content: CC BY-NC-SA 4.0

### Links

- GitHub: https://github.com/naturejx-source/fawen-pineapple
- All repos: https://github.com/naturejx-source

### Team

**WU, JINXIA (Rucia Woo)** — BSc Software Engineering | Cultural Computing | Web3 | Hong Kong
