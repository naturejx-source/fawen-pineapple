# FIRE:// Protocol — ETH Mexico 2026 BUIDL Submission

## Project Name
FIRE:// Protocol — Cultural Cryptography meets Multi-Chain Privacy DAO

## Tagline (1 sentence)
A privacy-preserving DAO where your wallet address is Cantonese, your identity is divination, your secrets grow stronger under attack, and your truths become NFTs across Midnight, Ethereum, and Solana.

## Short Description (2-3 sentences)
FIRE:// is a multi-chain privacy DAO that encodes all cryptographic primitives through traditional Chinese cultural systems. Wallet addresses read like Cantonese tea-restaurant orders, identities are generated through Song Dynasty plum blossom divination, and data is protected by cancer-metastasis-inspired encryption. Built with 4 custom Rust crates, a Tauri 2.x desktop app, an ERC-721 NFT contract on Ethereum Sepolia, and 9 ZK circuits targeting Midnight Network.

## Long Description (Markdown)

### What is FIRE://?

FIRE:// is a cultural cryptography protocol that replaces opaque hex hashes with culturally meaningful encodings:

- **Cangjie Base32**: 24 Chinese radicals + 8 trigrams encode content hashes
- **I Ching Base64**: 64 hexagram names encode data
- **Cantwords-256**: 256 Hong Kong Cantonese words form wallet addresses like `凍檸茶·走冰·菠蘿油·加底·叉燒·埋單`

This is not cosmetic localization — the cultural systems are structurally integrated into the cryptographic design.

### Multi-Chain Architecture

| Layer | Chain | Purpose |
|-------|-------|---------|
| Privacy DAO | Midnight Network | 9 ZK circuits (Compact language), hidden voting, private identity |
| Public NFT | **Ethereum Sepolia** | ERC-721 PineappleNFT contract (`0x5E059752e4a6a51A88Ba759c77D725B681224af9`) |
| Wallet Fallback | Solana (Phantom) | Multi-chain resilience, prevents wallet deadlock |
| Local Wallet | FIRE:// (Rust) | Cangjie Base32 encoding, works offline, never depends on browser extensions |
| Data | IPFS + Neo4j | Decentralized content storage + graph queries |
| AI | Local Ollama | Contrarian agent, fish personas (never on-chain) |

### Ethereum / EVM Integration

- **PineappleNFT.sol** (ERC-721) deployed on Ethereum Sepolia
- Contract: `0x5E059752e4a6a51A88Ba759c77D725B681224af9`
- Frontend supports **MetaMask** (EVM) + **Phantom** (Solana + EVM)
- Drag a pineapple bun upward -> local mint + on-chain ERC-721 mint
- All external wallets fail gracefully — local FIRE:// wallet always works

### What Makes It Novel

**1. Meihua Divination ID Generator**
Uses Song Dynasty numerology as a deterministic ID algorithm. Tap count + time -> trigrams -> life domain x emotion -> Cantonese identity like "CV石沉大海咩".

**2. Cancer Metastasis Encryption**
A defensive secret-sharing scheme inspired by cancer biology. When attacked, compromised particles become decoys filled with garbage. Surviving particles multiply and re-share the secret. The network grows stronger under attack.

**3. VDF Time Capsules**
Lock data for up to 50 years using sequential SHA3-256 chains. No shortcut exists — you must compute every hash. Locked data is indistinguishable from noise.

**4. Neo4j Knowledge Graph**
The entire Cantonese word library (8 life domains x 8 emotions x 5 phrases = 320 words) lives in a graph database.

### AI Integration

- **Shangguan Agent**: A contrarian-thinking AI persona (Ollama/llama3) that challenges DAO proposals before votes — serving as an AI governance auditor
- **Fish Personas**: Stinky Fish (emotional dumping ground) + Fragrant Fish (bold free speech) -> generate unique HK Fish NFTs with hybrid language personalities

### Tech Stack

Rust, Tauri 2.x, Solidity (ERC-721), SHA3-256, XOR Secret Sharing, VDF, Neo4j, IPFS, Ollama, Midnight Compact, ethers.js, Hardhat

### Proof of Existence

All code is timestamped via OpenTimestamps (anchored to Bitcoin blockchain) as of 2026-05-20.

### License

- Code: AGPL-3.0
- Creative Content: CC BY-NC-SA 4.0

### Links

- GitHub: https://github.com/naturejx-source/fawen-pineapple
- Ethereum Sepolia Contract: https://sepolia.etherscan.io/address/0x5E059752e4a6a51A88Ba759c77D725B681224af9
- All repos: https://github.com/naturejx-source

### Team

**WU, JINXIA (Rucia Woo)** — BSc Software Engineering | Cultural Computing | Web3 | Hong Kong
