# rust-hashcover

`hashcover` is a small Rust library of signing primitives for hashcover: BIP 360 P2MR outputs whose coins can be spent with an ordinary Schnorr signature or with a SHRINCS post-quantum signature (`OP_CHECKSHRINCS`).

It builds the address and signs both spending paths. It is not a wallet: it does not derive keys, track coins, build transactions or work out fees.

## Status

Experimental, unaudited, and not for real funds. The opcode byte `0xd2` is provisional in the specification. `address()` encodes regtest addresses only.

## The address

A P2MR output (witness version 2) committing to two tapscript leaves at depth 1:

- `<32-byte x-only key> OP_CHECKSIG`
- `<48-byte SHRINCS key> OP_CHECKSHRINCS`

The SHRINCS signature hash is BIP 342's with `key_version = 0x03` and domain separation context `b"bitcoin/tapscript"`. A witness is 135 bytes on the ECC path and 5,866 bytes on the SHRINCS path (stateless signature).

One pair of keys gives one address. A transaction may spend coins of several addresses: each input is signed with its own keys, against the real previous outputs of every input.

## Tests

Run the test suite with:

```sh
cargo test --locked --release
```

- `tests/node_script_vectors.rs`: verifies P2MR control blocks, leaf scripts, ECC and `key_version = 0x03` SHRINCS sighashes, and signature verdicts against the 16-entry script-asset subset.
- `tests/shrincs_vectors.rs`: verifies `bdk_shrincs` signature verdicts against all 41 SHRINCS node vectors.
- `tests/own_spends.rs`: verifies regtest-only P2MR address encoding, self-signed ECC and stateless SHRINCS spends with exact witness sizes, a transaction whose two inputs belong to two addresses, refusal of an input index past the last input, and rejection of `OP_CHECKSIG` with a SHRINCS key.

See `tests/data/README.md` for the test vector sources.

## Credits

This library is a thin layer over other people's work.

- **P2MR (BIP 360):** specified by Hunter Beast, Ethan Heilman and Isabel Foxen Duke.
- **`src/p2mr.rs`:** written by jbride as the `p2qrh`, then `p2tsh`, then `p2mr` module of Hunter Beast's rust-bitcoin fork (`https://github.com/cryptoquick/rust-bitcoin`), and kept current with rust-bitcoin there by Hunter Beast. Ported from branch `p2mr`, commit `0284deeb9df10da5bbe77ca04d1ad613460a55d6`. CC0-1.0.
- **SHRINCS:** specified by conduition, Ethan Heilman, Mikhail Kudinov, Oleksandr Kurbatov, Jonas Nick and remix7531 (draft BIP, `https://github.com/SHRINCS`).
- **`bdk_shrincs`:** the Rust implementation of SHRINCS, by Portland.HODL (`https://github.com/shrincsnet/bdk-dev`, commit `6c7e049a3416cc3ff1b635511419d62daefa0aec`). Every SHRINCS key, signature and verification here comes from that crate.
- **`OP_CHECKSHRINCS`:** specified by Brandon Black (`https://github.com/bitcoin-hashcover/bips`, branch `p2mr-checkshrincs`).
- **Test vectors:** from the Hashcover node (`https://github.com/bitcoin-hashcover/bitcoin`, commit `81b42da2ec52a6f0a7514cc5867e3a6d68ec232b`), a fork of Bitcoin Core. Portland.HODL contributed its SHRINCS verification and the SHRINCS vectors.
- **rust-bitcoin and rust-secp256k1:** by their contributors.

## Licence

MIT (see `LICENSE`), except:

- `src/p2mr.rs`, which keeps its CC0-1.0 licence;
- the files in `tests/data`, which come from the Hashcover node under the MIT licence in `tests/data/COPYING`.
