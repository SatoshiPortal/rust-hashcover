# bdk-hashcover

`bdk-hashcover` is a wallet library for hashcover: BIP 360 P2MR outputs whose coins can be spent with an ordinary Schnorr signature or with a SHRINCS post-quantum signature (`OP_CHECKSHRINCS`).

## Status

Experimental, unaudited, and not for real funds. The opcode byte `0xd2` is provisional in the specification. Addresses are produced for regtest only; every other network is refused.

## The address

A P2MR output (witness version 2) committing to two tapscript leaves at depth 1:

- `<32-byte x-only key> OP_CHECKSIG`
- `<48-byte SHRINCS key> OP_CHECKSHRINCS`

The SHRINCS signature hash is BIP 342's with `key_version = 0x03` and domain separation context `b"bitcoin/tapscript"`. A witness is 135 bytes on the ECC path and 5,866 bytes on the SHRINCS path (stateless signature).

## Tests

Run the test suite with:

```sh
cargo test --locked --release
```

- `tests/node_script_vectors.rs`: verifies P2MR control blocks, leaf scripts, ECC and `key_version = 0x03` SHRINCS sighashes, and signature verdicts against the 16-entry script-asset subset.
- `tests/shrincs_vectors.rs`: verifies `bdk_shrincs` signature verdicts against all 41 SHRINCS node vectors.
- `tests/own_spends.rs`: verifies regtest-only P2MR address encoding, self-signed ECC and stateless SHRINCS spends with exact witness sizes, and rejection of `OP_CHECKSIG` with a SHRINCS key.

See `tests/data/README.md` for the test vector sources.

## Sources and credits

- Hashcover specification: `https://github.com/bitcoin-hashcover/bips`, branch `p2mr-checkshrincs`
- `src/p2mr.rs`: ported from Hunter Beast's rust-bitcoin fork (`https://github.com/cryptoquick/rust-bitcoin`, branch `p2mr`, commit `0284deeb9df10da5bbe77ca04d1ad613460a55d6`), CC0-1.0
- SHRINCS signing: `bdk_shrincs` in `https://github.com/shrincsnet/bdk-dev`, commit `6c7e049a3416cc3ff1b635511419d62daefa0aec`
- `rust-bitcoin` 0.32

## Licence

MIT (see `LICENSE`), except `src/p2mr.rs`, which keeps its CC0-1.0 licence.
