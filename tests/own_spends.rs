use std::time::Instant;

use bitcoin::hashes::Hash as _;
use bitcoin::secp256k1::{schnorr, Message, Secp256k1};
use bitcoin::sighash::{Prevouts, SighashCache, TapSighashType};
use bitcoin::{
    absolute::LockTime, opcodes::all::OP_CHECKSIG, transaction::Version, Amount, Network::*,
    OutPoint, Script, ScriptBuf, TapNodeHash, Transaction, TxIn, TxOut, Txid, Witness,
    WitnessVersion,
};
use hashcover::{address::*, consts::*, keys::*, p2mr::*, script::*, sighash::*, spend::*};

const ECC_SECRET: [u8; 32] = [0x11; 32];
const SHRINCS_SEED: [u8; 48] = [0x22; 48];

fn setup() -> (WalletKeys, WalletTree) {
    let keys = WalletKeys::from_secrets(ECC_SECRET, SHRINCS_SEED).expect("keys");
    let tree = WalletTree::new(&keys);
    (keys, tree)
}

fn dummy_spend(tree: &WalletTree) -> (TxOut, Transaction) {
    let spk = output_script(tree);
    let (mut prevout, mut out) = (TxOut::NULL, TxOut::NULL);
    (prevout.value, prevout.script_pubkey) = (Amount::from_sat(100_000), spk.clone());
    (out.value, out.script_pubkey) = (Amount::from_sat(99_000), spk);
    let tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![TxIn::default()],
        output: vec![out],
    };
    (prevout, tx)
}

fn verify_spend(w: &Witness, tx: &Transaction, prevout: TxOut, keys: &WalletKeys, kind: LeafKind) {
    let expected_size = match kind {
        LeafKind::Ecc => ECC_WITNESS_SIZE,
        LeafKind::Shrincs => SHRINCS_WITNESS_SIZE,
    };
    assert_eq!(w.size(), expected_size);
    let items: Vec<&[u8]> = w.iter().collect();
    assert_eq!(items.len(), 3);
    let leaf = Script::from_bytes(items[1]);
    let b = prevout.script_pubkey.as_bytes();
    assert!(b.len() == 34 && b[0] == 0x52 && b[1] == 0x20);
    let root = TapNodeHash::from_slice(&b[2..34]).expect("32-byte root");
    let cb = P2mrControlBlock::decode(items[2]).expect("decode control block");
    assert!(cb.verify_script_in_merkle_root_path(leaf, root));
    assert_eq!(leaf_kind(leaf), Some(kind));
    let mut c = SighashCache::new(tx);
    let (prevouts, lh) = (Prevouts::All(&[prevout]), leaf.tapscript_leaf_hash());
    match kind {
        LeafKind::Ecc => {
            let pk = keys.ecc_pubkey();
            assert_eq!(leaf.as_bytes(), ecc_leaf(&pk).as_bytes());
            let (ty, p) = (TapSighashType::Default, prevouts);
            let h = c.taproot_script_spend_signature_hash(0, &p, lh, ty);
            let sig = schnorr::Signature::from_slice(items[0]).expect("schnorr sig");
            let msg = Message::from(h.expect("sighash"));
            let secp = Secp256k1::verification_only();
            assert!(secp.verify_schnorr(&sig, &msg, &pk).is_ok());
        }
        LeafKind::Shrincs => {
            let pk = keys.shrincs_pubkey();
            assert_eq!(leaf.as_bytes(), shrincs_leaf(pk).as_bytes());
            let h = shrincs_sighash(&mut c, 0, &prevouts, lh).expect("shrincs sighash");
            let ok = bdk_shrincs::verify(h.as_byte_array(), items[0], SHRINCS_CONTEXT, pk);
            assert!(ok);
        }
    }
}

#[test]
fn regtest_address_is_p2mr_and_other_networks_are_refused() {
    let (_, tree) = setup();
    let addr = address(&tree, Regtest).expect("regtest address");
    assert!(addr.to_string().starts_with("bcrt1z"));
    assert_eq!(addr.script_pubkey(), output_script(&tree));
    let prog = addr.witness_program().expect("witness program");
    assert_eq!(prog.version(), WitnessVersion::V2);
    assert_eq!(prog.program().as_bytes(), tree.merkle_root.as_byte_array());
    for net in [Bitcoin, Testnet, Testnet4, Signet] {
        assert!(address(&tree, net).is_err(), "{net} should be refused");
    }
}

#[test]
fn ecc_spend_verifies() {
    let (keys, tree) = setup();
    let (prevout, tx) = dummy_spend(&tree);
    let w = sign_ecc(&tx, 0, std::slice::from_ref(&prevout), &keys, &tree).expect("ecc sign");
    println!("ecc witness size: {} bytes", w.size());
    verify_spend(&w, &tx, prevout, &keys, LeafKind::Ecc);
}

#[test]
fn shrincs_spend_verifies() {
    let t0 = Instant::now();
    let keys = WalletKeys::from_secrets(ECC_SECRET, SHRINCS_SEED).expect("keys");
    let keygen_elapsed = t0.elapsed();
    let tree = WalletTree::new(&keys);
    let (prevout, tx) = dummy_spend(&tree);
    let t1 = Instant::now();
    let w =
        sign_shrincs(&tx, 0, std::slice::from_ref(&prevout), &keys, &tree).expect("shrincs sign");
    let sign = t1.elapsed();
    println!(
        "keygen: {keygen_elapsed:?}, sign: {sign:?}, witness: {} B",
        w.size()
    );
    verify_spend(&w, &tx, prevout, &keys, LeafKind::Shrincs);
}

#[test]
fn checksig_with_a_shrincs_key_is_refused() {
    let (keys, _) = setup();
    let mut bad = ScriptBuf::new();
    bad.push_slice(keys.shrincs_pubkey().as_bytes());
    bad.push_opcode(OP_CHECKSIG);
    assert_eq!(leaf_kind(&bad), None);
}

#[test]
fn a_transaction_spending_two_addresses_verifies() {
    let (keys_a, tree_a) = setup();
    let keys_b = WalletKeys::from_secrets([0x33; 32], [0x44; 48]).expect("keys");
    let tree_b = WalletTree::new(&keys_b);
    let (spk_a, spk_b) = (output_script(&tree_a), output_script(&tree_b));
    let txout = |s, script_pubkey| TxOut {
        value: Amount::from_sat(s),
        script_pubkey,
    };
    let txin = |v| TxIn {
        previous_output: OutPoint::new(Txid::all_zeros(), v),
        ..Default::default()
    };
    let prevouts = [txout(100_000, spk_a.clone()), txout(50_000, spk_b)];
    let tx = Transaction {
        version: Version::TWO,
        lock_time: LockTime::ZERO,
        input: vec![txin(0), txin(1)],
        output: vec![txout(149_000, spk_a)],
    };
    let w0 = sign_ecc(&tx, 0, &prevouts, &keys_a, &tree_a).expect("ecc sign");
    let w1 = sign_shrincs(&tx, 1, &prevouts, &keys_b, &tree_b).expect("shrincs sign");

    let mut cache = SighashCache::new(&tx);
    let p = Prevouts::All(&prevouts);
    let lh0 = tree_a.ecc_leaf.tapscript_leaf_hash();
    let h0 = cache
        .taproot_script_spend_signature_hash(0, &p, lh0, TapSighashType::Default)
        .expect("ecc sighash");
    let sig0 = schnorr::Signature::from_slice(w0.iter().next().expect("ecc sig")).expect("sig");
    let secp = Secp256k1::verification_only();
    assert!(secp
        .verify_schnorr(&sig0, &Message::from(h0), &keys_a.ecc_pubkey())
        .is_ok());

    let lh1 = tree_b.shrincs_leaf.tapscript_leaf_hash();
    let h1 = shrincs_sighash(&mut cache, 1, &p, lh1).expect("shrincs sighash");
    let sig1 = w1.iter().next().expect("shrincs sig");
    assert!(bdk_shrincs::verify(
        h1.as_byte_array(),
        sig1,
        SHRINCS_CONTEXT,
        keys_b.shrincs_pubkey(),
    ));
}

#[test]
fn an_input_index_past_the_last_input_is_refused() {
    let (keys, tree) = setup();
    let (prevout, tx) = dummy_spend(&tree);
    let prevouts = std::slice::from_ref(&prevout);
    assert!(sign_ecc(&tx, 1, prevouts, &keys, &tree).is_err());
    assert!(sign_shrincs(&tx, 1, prevouts, &keys, &tree).is_err());
}
