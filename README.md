# Thalos Court

Soroban contract for **escalated disputes** on Thalos. Its `C...` address is set as the `disputeResolver` of a [Trustless Work](https://github.com/Trustless-Work/trustlesswork-smart-contract-stellar) V1 single-release escrow. When a dispute is opened, a panel of 3 judges votes on-chain; two matching votes fix the outcome, and the contract itself calls `resolve_dispute` on the escrow.

- **No admin, no pause, no upgrade path, no custody.** The contract never holds funds and exposes no route to `withdraw_remaining_funds`.
- **Panel is sealed.** Once 3 judges accept, nobody can remove or replace them, not even both parties. If the panel is not complete within the formation window, the pre-agreed fallback applies.
- **Testnet only** for the Instaward SOW (v2).

Layout follows Trustless Work: `contract.rs` (entry), `core/` (logic), `storage/`, `error.rs`, `events/`, `tests/`.

> The repository and crate are still named `dispute-registry` from Week 1. Renaming to `court` is tracked in the alignment issue. Until then, commands below use `-p dispute-registry`.

Design reference: issue #2 and the contract plan (architecture, state diagram, sequence, data model, invariants).

## Status

| Area | State |
|---|---|
| Week 1 skeleton (PR #1) | Compiles to Wasm. Still shaped for the old design (admin, executor, judge pool, rounds). Being aligned to SOW v2. |
| Native `cargo test` | Green after the fix in [Known issue](#known-issue-cargo-test-and-ed25519-dalek). |

## Build and test

Requirements: Rust (see `rust-toolchain.toml`) with the `wasm32v1-none` target, and the Stellar CLI matching the SDK's protocol.

```bash
rustup target add wasm32v1-none

# native tests, with the lockfile exactly as committed
cargo test --locked -p dispute-registry

# Wasm build (what gets deployed)
stellar contract build
```

`make test` runs the build first and then `cargo test`.

### Known issue: `cargo test` and `ed25519-dalek`

A fresh resolve pulls `ed25519-dalek 3.0.0`, and `soroban-env-host 23.0.1` (used by `soroban-sdk` testutils) does not compile against it. Wasm builds are not affected, only native tests.

Fix, already applied to `Cargo.lock`:

```bash
cargo update -p ed25519-dalek@3.0.0 --precise 2.2.0
```

Rules that follow from this:

1. Commit `Cargo.lock`. Never run a bare `cargo update`.
2. Use `--locked` in any automated run.
3. Pin `soroban-sdk` to one exact version (today `=23.0.2`) and revisit dalek only when the SDK is bumped.

Two skeleton bugs surfaced once the host compiled, both fixed:

- `tests/constructor.rs` imported `DisputeRegistryContractClient` from the crate root; it lives in `crate::contract`.
- `Dispute.decided_share: Option<Share>` does not convert to `ScVal` under testutils when `Share` is an integer enum. It is `Option<u32>` now. The court model replaces `Share` with outcome indexes, so this goes away.

## What changes in the contract

| Item | In the repo today | Action |
|---|---|---|
| Design | Registry with admin, executor, pool of judges, rounds, `record_execution` | Replace with the court model in issue #2: configure and approve, sealed panel of 3, two-matching-votes, settle, expire, execute. No admin. |
| `SPEC.md` | Old design | Rewrite from the court plan |
| `DataKey`, `Config`, `Dispute` in `storage/types.rs` | `Admin`, `Executor`, `Judge(Address)`, `Dispute(u64)`; `Share` enum | Key by escrow address; add outcomes in bps, `config_hash`, approvals, judges with state, `sealed`, windows, fallback, votes, `executed` |
| `contract.rs` / `core/registry.rs` | `register_judge`, `open_dispute`, `record_execution`, ... | Replace with the function set in the plan; rename `registry` to `court` |
| `error.rs` | Includes `NotImplemented` | Replace with the real error set as functions land |
| `events/handler.rs` | Uses deprecated `events().publish` | Use `#[contractevent]`; one event per state transition |
| `tests/` | One file, two tests, one checks "not implemented" | Remove the placeholder test; one file per area (config, panel, voting, settle, expire, execute, invariants) |
| `rust-toolchain.toml` | `channel = "stable"` (floats) | Pin an exact version once builds are green on it |
| `Makefile` | `test` builds first | Add `test-locked` and `fmt-check` targets |
| README | Old design, "Week 1" notes, Nest signing rule | This file. Remove the executor/admin signing rule and the "cargo test fails" note |
| `SECURITY.md`, issue and PR templates | Missing | Add |

## Alignment with the SOW

| Design rule in this repo | SOW v2 | Status |
|---|---|---|
| No admin, pause or upgrade function | 4.1, Deliverable 1 (f) | Matches |
| No route to `withdraw_remaining_funds` | 4.1, Deliverable 2 (b) | Matches |
| Three distinct judges agreed by both parties; Thalos cannot appoint or replace | 4.3 Panel | Matches |
| Two matching votes decide; fallback on expiry; joint settlement before expiry | 4.1 (d), (e); 4.3 | Matches |
| Both parties approve the configuration before funding | 4.1 (b); 4.3 Escrow configuration | Matches. The binding mechanism (hash in `engagementId`) is a candidate to be tested. |
| Panel sealed once 3 judges accept; seats can be filled after the escrow exists, until quorum or the formation window ends | 4.3 says judges are agreed "before funding"; 4.1 excludes "automated judge replacement" | Extension. Needs written confirmation from the Chapter Lead. |
| Direct, public votes (no commit-reveal) | 4.1 (c), Deliverable 3 (a) | Matches. Sealed voting is a possible future Court version, out of scope. |
| Week 1 compatibility gate with the escrow factory as the fallback path | 4.5 | Matches |

## Statement of Work (Instaward SOW v2)

This section reproduces the scope of the SOW submitted to the Instawards program. The contract in this repository is the Deliverable 1 and Deliverable 2 work. Where the code, the design notes and this text disagree, the SOW text prevails until a change is agreed in writing with the Chapter Lead (see 4.5).

| | |
|---|---|
| Project | Thalos |
| Builder / team | Thalos Team |
| Ambassador Chapter Lead | Alejandra Vargas |
| Submitted | December 7th, 2026 |
| Sprint | 30 calendar days, starting December 21st, 2026 or the first Monday after the approval notice. Day 1 is the start day. If approval comes later, all dates move by the same number of days. |
| Budget | $5,000 USDC, tied to three milestones |

### 3. Problem and objective

**Problem.** Thalos is a digital agreements platform that helps people and businesses make conditional payments on Stellar using Trustless Work escrows. Today, dispute resolution depends on a platform-controlled resolver. Participants cannot independently verify and enforce a panel's decision without trusting the platform to execute it. The previous proposal also placed judge registration under Thalos's control.

Thalos needs a dispute process in which the parties agree to the panel, judges vote using their own wallets, and the decision can be executed without a Thalos-controlled resolver account.

**Objective.** Within 30 days, Thalos will build, test and deploy a Soroban dispute contract on Stellar testnet for a three-judge panel agreed upon by both parties. Subject to a Week 1 compatibility test, the contract will execute the panel's decision through a Trustless Work V1 single-release escrow without a Thalos-controlled resolver account.

The contract never holds funds and does not replace Trustless Work, which remains the escrow layer. If the Week 1 compatibility test fails, any change to scope, evidence or acceptance requires written agreement with the Chapter Lead (see 4.5).

### 4. Scope of work

#### 4.1 In-scope deliverables

**Deliverable 1. Soroban dispute contract (Rust) with automated tests, deployed on Stellar testnet.**
A new smart contract that governs each dispute case. It will:

- (a) Record the escrow, the parties, three party-approved judges, the permitted outcomes, the deadline and the fallback.
- (b) Require both parties to approve the case configuration before funding.
- (c) Record each judge's acceptance and one wallet-authorized vote per judge.
- (d) Finalize when two judges choose the same outcome.
- (e) Allow a jointly authorized settlement before expiry and apply the pre-agreed fallback after expiry if no decision was reached.
- (f) Have no Thalos administrator, pause function or upgrade function.

Automated tests will cover valid and rejected actions, including unauthorized votes, duplicate votes and attempts to alter finalized outcomes.

*Why it matters.* Today the outcome of a dispute depends on trusting the platform. A contract that Thalos cannot administer, pause or upgrade means the process is enforced by code anyone can inspect, and Stellar keeps a permanent, public record of who decided what and when.

**Deliverable 2. Trustless Work integration.**
Test whether a Soroban contract address can be configured as the `disputeResolver` of the selected Trustless Work V1 single-release escrow on testnet. If it is compatible, the work will:

- (a) Integrate the dispute contract with the escrow so that anyone can submit the execution transaction, but the contract invokes resolution only with the finalized decision or the pre-agreed fallback.
- (b) Leave Thalos without a resolver key or an unrestricted withdrawal route: the contract will expose no path to the escrow's remaining-funds withdrawal function.
- (c) Verify the escrow configuration before relying on it.
- (d) Calculate distributions from the applicable on-chain balance at execution and account for Trustless Work fees and rounding.

*Why it matters.* This is what removes Thalos from the execution step: the decision is enforced through the escrow's own resolver role instead of an account the platform controls.

**Deliverable 3. Verification and demonstration.**

- (a) A read-only public page displaying the escrow reference, panel, votes, decision and execution transaction.
- (b) One complete testnet demonstration.
- (c) A test report.
- (d) A short open-source integration guide.

*Why it matters.* This closes the loop: anyone can confirm a dispute outcome without reading code, and the guide makes the approach reusable by other Stellar builders.

**Out of scope.**

- Mainnet deployment and an independent security audit.
- Open judge registration, staking, reputation and identity verification.
- Claims that distinct judge wallets guarantee distinct people or prevent collusion.
- Appeals and automated judge replacement.
- Multi-release escrows.
- A new chat or private evidence-storage system.
- Modifications to the Trustless Work escrow contract.
- x402, API monetization and broader SDK development.

#### 4.2 Budget and milestones

Requested budget: **$5,000 USDC**, covering 30 days of focused smart contract and integration engineering, allocated to new on-chain work, the public verification page and documentation. No part is allocated to UI-only refinements.

| Milestone | Amount | Deliverable | Accepted when |
|---|---|---|---|
| 1 | $1,800 | Deliverable 1 | The contract is deployed on testnet and the test report shows every rule passing, including the negative tests (end of Week 2). The Week 1 compatibility gate results (see 4.5) are reported with this milestone. |
| 2 | $1,700 | Deliverable 2 | The compatibility report is delivered and, if the gate succeeded, the dispute contract resolves a testnet escrow with transaction hashes, including tests of unauthorized execution and withdrawal paths (end of Week 3). If the gate failed, acceptance follows the written agreement described in 4.5. |
| 3 | $1,500 | Deliverable 3 | The verification page is public, one complete testnet demonstration with explorer links is delivered, and the test report, repository and integration guide are published (end of the final period, Day 30). |

If the program pays in a single release, the same three milestones act as acceptance checkpoints for the Chapter Lead. Payment timing and acceptance remain subject to Instawards program rules.

#### 4.3 Decision rules

- **Panel.** The payer and provider agree to three distinct judge addresses before funding. Each judge accepts and votes using their own wallet. Thalos cannot unilaterally appoint or replace a judge for the case.
- **Voting.** The agreed options are full payment to the provider, full return to the payer, or a partial split agreed in advance. Two matching votes determine the decision. If the deadline expires without two matching votes, the fallback applies.
- **Fallback.** Before funding, both parties accept a deadline and a predetermined distribution: refund, provider payment or a specified split. Before expiry, both parties may instead jointly authorize a settlement. Applying the fallback requires a transaction submitted by an actor willing to pay the network fee.
- **Escrow configuration.** Before funding, the parties verify the escrow address, resolver, parties and agreed dispute configuration. The mechanism binding these terms to funding will be specified and tested during the sprint; storing a hash in `engagementId` is a candidate, not an already verified guarantee.
- **Execution.** The intended design is for the dispute contract to act as the escrow's resolver and calculate the authorized distribution at execution. It will not rely on a Thalos-controlled wallet to choose or execute the outcome. Contract-to-contract compatibility with the selected V1 deployment remains to be validated.
- **Balance and fees.** The design will not assume that the escrow balance remains fixed during a dispute. It will use the applicable on-chain balance at execution and document Trustless Work protocol fees, platform fees and rounding. A zero platform fee does not necessarily mean a zero protocol fee.
- **Residual trust.** The panel is agreed upon by the parties; it is not represented as a Sybil-resistant or institutionally independent jury. Trustless Work's existing `platformAddress` retains its protocol permissions, including powers that must be reviewed before funding; for example, the platform role can open a dispute on a funded escrow, which could delay a payment until the panel decides or the fallback applies, but cannot choose or execute the outcome. Thalos may operate the interface and notifications, but not a privileged dispute-contract account.

#### 4.4 Dependencies

- **External services.** Stellar testnet and Soroban RPC, and a selected Trustless Work V1 single-release escrow deployment.
- **Wallets and accounts.** Wallets capable of signing the required Stellar/Soroban operations, and testnet accounts and assets for the parties, judges and transaction submitter.
- **Public evidence.** Access to public transaction history for the demonstration.
- **To be agreed before the sprint.** Judge compensation and who provides the testnet network fees.

#### 4.5 Compatibility gate and contingency

**Week 1 gate.** During Week 1, the team will attempt to:

1. Configure a testnet V1 single-release escrow with the dispute contract's `C...` address as `disputeResolver`, deploying through the escrow factory directly if the Trustless Work API does not accept a contract address.
2. Open a dispute and invoke escrow resolution from the dispute contract.
3. Confirm the resulting distribution and relevant fees on-chain.

The team will share the outcome and transaction hashes, or a written failure report, with the Chapter Lead.

**If compatibility fails.** Thalos and the Chapter Lead must agree in writing on any change to scope, evidence or acceptance before continuing with a substitute. A Thalos-controlled backend executor will not be represented as an equivalent decentralized solution. If no agreement is reached, the original integration deliverable remains unmet.

### 5. Timeline

Weeks and days are counted from the sprint start day, which is day 1.

| Week | Planned work | Expected output |
|---|---|---|
| Week 1 (Days 1-7) | Specify case rules and run the compatibility gate. | Specification and testnet results. |
| Week 2 (Days 8-14) | Implement panel configuration, acceptance, voting, deadline and fallback. | Contract and automated tests. |
| Week 3 (Days 15-21) | Integrate escrow resolution if the gate succeeds; test unauthorized execution and withdrawal paths. | Integration code and test results. |
| Final period (Days 22-30) | Deploy, demonstrate one case, publish the page and guide. | Contract ID, transaction hashes, page and repository. |

### 6. Evidence of completion

| Deliverable | Evidence | What it shows |
|---|---|---|
| 1 | Testnet contract ID, source repository and positive/negative test report. | Anyone can open the contract ID in a Stellar explorer and see the deployed contract and its events. The test report shows each rule with its passing positive and negative tests. |
| 2 | Compatibility report and transaction hashes linking the dispute decision to escrow resolution. | Whether a contract address works as the escrow's `disputeResolver` and, if it does, the transactions that link the panel's decision to the escrow's resolution. If it does not, a written failure report is shared with the Chapter Lead. |
| 3 | Public verification-page URL, demonstration, explorer links and integration guide. | One complete testnet case: the escrow reference, the panel, the votes, the decision and the execution transaction, all verifiable on the public page and in a Stellar explorer. |


## License

See `LICENSE`.

