# SHRINCS test vectors

`shrincs_vectors.json` is copied unchanged from the hashcover Bitcoin node repository.

- Source URL: `https://raw.githubusercontent.com/bitcoin-hashcover/bitcoin/81b42da2ec52a6f0a7514cc5867e3a6d68ec232b/src/test/data/shrincs_vectors.json`
- Commit: `81b42da2ec52a6f0a7514cc5867e3a6d68ec232b`
- SHA-256: `d059dde3bba7b656e95b059866f5c094914ae93817d8eae2fd8cfd27c556387c`
- Contributed to the Hashcover node by Portland.HODL.

# Script-asset subset vectors

`pq_script_assets_subset.json` holds 16 entries extracted from the hashcover Bitcoin node repository.

- Source URL: `https://raw.githubusercontent.com/bitcoin-hashcover/bitcoin/81b42da2ec52a6f0a7514cc5867e3a6d68ec232b/src/test/data/pq_script_assets.json`
- Commit: `81b42da2ec52a6f0a7514cc5867e3a6d68ec232b`
- Source SHA-256: `c7c06f3b206dbc9cdab6c88ba3c9620e5bbba920b13ec8301441d441b4467642`
- Command: `python3 -I tools/extract_script_vectors.py pq_script_assets.json tests/data/pq_script_assets_subset.json`
- Subset SHA-256: `0974c274faeefacd27404f3a66978f56622f55ad5550d751b11d6e3113bff408`

# Licence

Both files come from the Hashcover node, a fork of Bitcoin Core, under the MIT licence. `COPYING` is that repository's licence file at the same commit, unchanged (SHA-256 `b028769f3852a9368ab10bd754ff01ebb741f84a2fa658c9aff82a631bc6ecfc`).
