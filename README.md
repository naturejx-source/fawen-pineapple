# FIRE:// Protocol (發瘟菠蘿)

> Cultural computing meets decentralized identity — Cangjie Base32, I Ching Base64, Meihua divination, IPFS on-chain storage, FHE encryption, and a Tauri desktop dApp.

## Overview

FIRE:// reimagines digital identity through Chinese cultural computing. Users "tap a pineapple bun" to generate unique IDs using Meihua Yishu divination, encoded with Cangjie radicals and uploaded to IPFS.

**Tech Stack**: Python + IPFS (Kubo v0.29) + SHA3-256 + FHE (concrete) + Tauri 2.x (Rust)

## Encoding Systems

### Cangjie Base32
24 Cangjie radicals + 8 trigrams = 32 characters:
```
日月金木水火土竹戈十大中一弓人心手口尸廿山女田難 + 乾坤震巽坎離艮兌
```

### Hexagram Base64
The 64 hexagrams of the I Ching as a Base64 encoding standard.

## How It Works

```
User taps pineapple bun (3-7 times)
  -> Meihua Yishu calculation
  -> Upper/Lower trigram generation
  -> Life x Emotion matrix mapping
  -> Cantonese word + particle selection
  -> Cangjie Base32 backend ID
  -> Upload to IPFS -> CID
  -> Encode CID in Cangjie/Hexagram
```

## Files

| File | Description |
|------|-------------|
| `main.py` | Standalone CLI version (no IPFS) |
| `play_ipfs.py` | Full version with real IPFS upload (from WSL2) |
| `cangjie_codec.py` | Base32/Base64/IPFS encoding library (from WSL2) |
| `index.html` | Web frontend for pineapple dApp (from WSL2) |
| `fire_tauri_ui.html` | Tauri 2.x desktop app frontend with CSS animations |
| `fhe_to_ipfs.py` | FHE encryption -> IPFS pipeline (from WSL2) |
| `wallet_demo.py` | Ethereum wallet principle demo (from WSL2) |
| `words.json` | Cantonese word library by life x emotion |
| `particles.json` | Cantonese sentence-final particles by trigram |
| `fire-tauri/` | Full Tauri 2.x desktop app source (Rust backend + HK-styled frontend) |

## FIRE Tauri Desktop App

The `fire-tauri/` directory contains the complete Tauri 2.x desktop app — "FIRE - 係咁先":

- **Frontend** (`dist/index.html`): Pineapple bun clicker with CSS animations (奶茶色 background, 菠蘿包金黃色, 厚切黃油)
- **Backend** (`src-tauri/`): Rust + Tauri 2.x, window title "FIRE - 係咁先"
- Tap the pineapple bun to generate 牛馬幣 (NiuMa Coins)

```bash
# Build and run (requires Rust + Tauri CLI)
cd fire-tauri/src-tauri
cargo tauri dev
```

## Web3 Stack (developed in WSL2 Ubuntu)

- **IPFS Kubo v0.29** — Decentralized content-addressed storage
- **FHE (concrete-python)** — Fully Homomorphic Encryption, data stays encrypted on IPFS
- **Tauri 2.x** — Rust desktop app wrapping the pineapple bun UI
- **Ethereum wallet** — Key pair generation, transaction signing, signature verification

## Usage

```bash
# Standalone (no IPFS needed)
python main.py

# With IPFS (requires ipfs daemon running in WSL2)
python play_ipfs.py

# FHE + IPFS demo
python fhe_to_ipfs.py
```

## Related Repositories

- [cangjie-ai](https://github.com/naturejx-source/cangjie-ai) — Cantonese AI using same cultural computing concepts
- [web3-ux-contracts](https://github.com/naturejx-source/web3-ux-contracts) — Smart contracts for the broader ecosystem

## Author

**WU, JINXIA (Rucia Woo)** — BSc Software Engineering | Cultural Computing | Web3 Builder
