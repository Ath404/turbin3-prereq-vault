# Turbin3 Builders Cohort — Prerequisite Challenge

Anchor vault program extended so that `withdraw` performs a **CPI into the Turbin3
registration program** to create the application account and record a GitHub handle.

## Result (devnet)

| | |
|---|---|
| Vault program (deployed by me) | `DDxnxVcc1QWAhJkyxC78FaeQ9zLgbTFiKXdMgm228kvv` |
| Registration program (CPI target) | `TRBZyQHB3m68FGeVsqTK39Wm4xejadjVhP5MAZaKWDM` |
| Wallet | `4nMiMg5JitH6boaKby46ibc9eHL6ga77e1wFVgD412CB` |
| Application PDA `["prereqs", user]` | `Fnt3pVrd8BUtczatspaa8MQdVX11u5gMAySGMFixWb5N` |
| Recorded `github` | `Ath404` |
| Withdraw tx (contains the CPI) | `dPV3GQYGhBvFCcvWvBaBGXNLhxDev2pvyeABT6mQNRtiJjwXWMhEYUZucpSv8ur3Y8mYhyB8FMZugDmUu6zac8q` |

## Accounts

- **`vault_state`** — PDA `["state", user]`, owned by the vault program. Stores `vault_bump`
  and `state_bump` so later instructions never have to re-derive them.
- **`vault`** — PDA `["vault", vault_state]`, a `SystemAccount` that holds the lamports.
  It has no private key, so the program signs for it with its seeds.
- **`application_account`** — PDA `["prereqs", user]` derived **under the registration
  program** (`seeds::program`). Passed in unchecked because the registration program is
  the one that allocates and writes it.

## Instructions

| Instruction | Effect |
|---|---|
| `initialize` | Creates `vault_state`, stores both bumps. Vault PDA exists but is empty. |
| `deposit(amount)` | CPI to System Program: user → vault. User signs. |
| `withdraw(amount)` | CPI to System Program: vault → user (**vault PDA signs**), then **CPI to the registration program's `initialize(github)`**. |
| `close` | Drains the vault and closes `vault_state`, rent back to the user. |

## The CPI

The registration program's `initialize` requires `user` to be a **signer**. `user` already
signed the outer transaction and a signature propagates down through a CPI, so this call
needs a plain `CpiContext::new` — no signer seeds. That is the opposite of the lamport
transfer immediately above it, which *does* need `new_with_signer` because the vault PDA
cannot sign for itself.

```rust
let cpi_accounts = Initialize {
    user: self.user.to_account_info(),
    account: self.application_account.to_account_info(),
    system_program: self.system_program.to_account_info(),
};
let cpi_ctx = CpiContext::new(self.application_program.key(), cpi_accounts);
initialize(cpi_ctx, GITHUB_USERNAME.to_string())?;
```

The interface comes from `declare_program!(registration)`, which generates a typed Rust
client from `idls/registration.json` at compile time.

## Notes

- `anchor-lang` 1.1.2: `CpiContext::new` takes a `Pubkey` program id, not an `AccountInfo`.
- Registration is **one per wallet** — `withdraw` succeeds exactly once per wallet.
- `Anchor.toml`'s test script was changed from `pnpm exec` to `./node_modules/.bin/ts-mocha`;
  pnpm 11 hard-fails the run on `ERR_PNPM_IGNORED_BUILDS`.

## Run

```bash
anchor build
anchor deploy --provider.cluster devnet
anchor test --skip-build --skip-deploy --provider.cluster devnet
```
