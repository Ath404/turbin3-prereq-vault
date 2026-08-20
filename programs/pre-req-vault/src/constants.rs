use anchor_lang::prelude::*;

#[constant]
pub const COUNTER_SEED: &[u8] = b"counter";

#[constant]
pub const HELLO_WORLD_LAMPORTS: u64 = 1;

#[constant]
pub const MAX_COUNT: u64 = 10;

/// GitHub handle recorded on-chain by the registration program's `initialize`
/// instruction. The `withdraw` instruction has no argument for it, so it is
/// compiled into the program itself.
pub const GITHUB_USERNAME: &str = "Ath404";
