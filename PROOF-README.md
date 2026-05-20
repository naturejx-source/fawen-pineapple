# Proof of Existence — OpenTimestamps

## What is this?

This directory contains cryptographic proof that the FIRE:// Protocol codebase
existed at a specific point in time (2026-05-20), anchored to the Bitcoin blockchain
via OpenTimestamps.

## Files

- `proof-of-existence.txt` — The signed document listing all 7 repo commit hashes
- `proof-of-existence.ots.pending-a` — OTS proof from calendar A (pending Bitcoin block)
- `proof-of-existence.ots.pending-b` — OTS proof from calendar B (pending Bitcoin block)

## SHA256 of proof document

`0d3e996117b9975b37e1c49c5cc623bf55571b8223af7e80a9dd49721e897ecd`

## How to verify (after Bitcoin confirmation, ~2-24 hours)

```bash
pip install opentimestamps-client
ots verify proof-of-existence.ots.pending-a
```

## What this proves

- All 7 repositories existed with specific commit hashes on 2026-05-20
- The code was authored by WU, JINXIA (Rucia Woo)
- Licensed under AGPL-3.0 (code) + CC BY-NC-SA 4.0 (creative content)
- This timestamp is independent of GitHub (Bitcoin blockchain is the authority)

## Status

The OTS proofs are currently PENDING — they will be fully confirmed after being
included in a Bitcoin block (typically 1-24 hours). After confirmation, the proofs
become permanently verifiable against the Bitcoin blockchain.
