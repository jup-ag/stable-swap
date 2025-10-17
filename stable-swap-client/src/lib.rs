//! A Curve-like program for the Solana blockchain.
#![deny(clippy::unwrap_used)]
#![deny(rustdoc::all)]
#![allow(rustdoc::missing_doc_code_examples)]
#![deny(missing_docs)]

pub mod error;
pub mod fees;
pub mod instruction;
pub mod state;

// The library uses this to verify the keys
solana_pubkey::declare_id!("SSwpkEEcbUqx4vtoEByFjSkhKdCT862DNVb52nZg1UZ");
