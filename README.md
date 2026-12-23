# Thalos Dispute Registry

Soroban contract for **escalated** disputes on Thalos. It records the party-agreed panel, votes, settlement or fallback, and (after the Week 1 gate) invokes Trustless Work `resolve_dispute`. **It never holds funds and does not replace Trustless Work.**

Layout follows [Trustless Work’s Stellar escrow contract](https://github.com/Trustless-Work/trustlesswork-smart-contract-stellar): `contract.rs` is the entry, `core/` is logic, `storage/`, `error.rs`, `events/`, `tests/`.

## Internal — not GrantFox

This repository is the **Instaward LATAM team sprint** (SOW v2, accepted 14 Dec 2026). Issues and PRs here are for:

- [@Kalchaqui](https://github.com/Kalchaqui) (Diego) — contract + Nest convenience
- [@leandromasotti](https://github.com/leandromasotti) (Lea) — review / merge
- [@ManuelJG1999](https://github.com/ManuelJG1999) (Manu) — review

**Do not pick these up as GrantFox OSS.** They are not labeled `GrantFox OSS` / `Maybe Rewarded`.

## Instaward (won 14 Dec 2026 — SOW v2)

Source of truth: [`SPEC.md`](SPEC.md). Three judges agreed by the parties **before funding**. No admin, pause, or upgrade. This contract’s `C…` is the TW V1 `disputeResolver` if the Week 1 gate passes.

Entrypoints: `configure` / `approve` / `accept_seat` / `vote` / `settle` / `apply_fallback` / `execute` / `get_case`. `execute` still returns `EscrowInvokeNotWired` until the contract can call TW `resolve_dispute`. There is no Thalos executor key.

## Build

```bash
rustup target add wasm32v1-none
stellar contract build
```

Week 1 compile gate is **Wasm** (`stellar contract build`). Native `cargo test` currently fails inside `soroban-env-host` 23.0.1 (`ed25519-dalek` 3 vs `rand_core`); tests land with issue #13.

## Signing (team rule)

Nest **does not** store a dispute secret. It may build unsigned XDR. Parties approve the case, judges sign their own votes, and anyone may submit `execute`. If the Week 1 gate passes, this contract — not a Thalos Freighter — is the TW `disputeResolver`.
