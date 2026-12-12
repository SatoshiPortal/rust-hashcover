use bitcoin::hashes::Hash as _;
use bitcoin::secp256k1::{Message, Secp256k1};
use bitcoin::sighash::{Prevouts, SighashCache, TapSighashType};
use bitcoin::{Transaction, TxOut, Witness};

use crate::consts::SHRINCS_CONTEXT;
use crate::keys::WalletKeys;
use crate::script::{LeafKind, WalletTree};
use crate::{sighash::shrincs_sighash, Error};

fn sign_path(
    tx: &Transaction,
    idx: usize,
    prevouts: &[TxOut],
    keys: &WalletKeys,
    tree: &WalletTree,
    kind: LeafKind,
) -> Result<Witness, Error> {
    let (leaf, cb) = match kind {
        LeafKind::Ecc => (&tree.ecc_leaf, &tree.ecc_control_block),
        LeafKind::Shrincs => (&tree.shrincs_leaf, &tree.shrincs_control_block),
    };
    tx.tx_in(idx).map_err(|e| Error::Sighash(e.into()))?;
    let prevouts = Prevouts::All(prevouts);
    let mut cache = SighashCache::new(tx);
    let lh = leaf.tapscript_leaf_hash();
    let sig = match kind {
        LeafKind::Ecc => {
            let ty = TapSighashType::Default;
            let h = cache.taproot_script_spend_signature_hash(idx, &prevouts, lh, ty);
            let msg = Message::from(h.map_err(Error::Sighash)?);
            let sig = Secp256k1::signing_only().sign_schnorr_no_aux_rand(&msg, keys.ecc_keypair());
            sig.serialize().to_vec()
        }
        LeafKind::Shrincs => {
            let h = shrincs_sighash(&mut cache, idx, &prevouts, lh)?;
            let sk = keys.shrincs_secret();
            bdk_shrincs::sign(h.as_byte_array(), SHRINCS_CONTEXT, sk, None, None)
                .map_err(Error::Shrincs)?
        }
    };
    let mut witness = Witness::new();
    witness.push(sig);
    witness.push(leaf.as_bytes());
    witness.push(cb.serialize());
    Ok(witness)
}

/// Signs one input on the ECC path. `prevouts` are the outputs spent by the transaction's
/// inputs, in input order; the one at `input_index` must pay `tree`'s address.
pub fn sign_ecc(
    tx: &Transaction,
    input_index: usize,
    prevouts: &[TxOut],
    keys: &WalletKeys,
    tree: &WalletTree,
) -> Result<Witness, Error> {
    sign_path(tx, input_index, prevouts, keys, tree, LeafKind::Ecc)
}

/// Signs one input on the stateless SHRINCS path. `prevouts` are the outputs spent by the
/// transaction's inputs, in input order; the one at `input_index` must pay `tree`'s address.
pub fn sign_shrincs(
    tx: &Transaction,
    input_index: usize,
    prevouts: &[TxOut],
    keys: &WalletKeys,
    tree: &WalletTree,
) -> Result<Witness, Error> {
    let kind = LeafKind::Shrincs;
    sign_path(tx, input_index, prevouts, keys, tree, kind)
}
