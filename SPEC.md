# SPEC — Dispute contract (Instaward won, SOW v2)

**Source of truth:** `Thalos-Instaward-SOW-Dispute-Resolution-v2.docx` (submitted 7 Dec 2026, accepted 14 Dec 2026).

**Sprint:** day 1 = 21 Dec 2026 (or the first Monday after the approval notice). Duration 30 calendar days.

**This file replaces the November SPEC.** The November SOW (admin registry + Thalos executor as `disputeResolver`) was rejected on SECURITY. Do not reintroduce `admin`, `executor`, `register_judge`, or `record_execution`.

**Out of this Instaward (explicit in the won SOW):** permissionless/open judge registration, bonding/staking, reputation, appeals, automated judge replacement, multi-release, x402, Nest as resolver, replacing Trustless Work, mainnet, audit.

Manu’s “Thalos Court” (bonded self-register) is a later phase. Not this 30-day contract.

---

## 1. What this contract is

A **decision layer** on Stellar testnet. It never holds USDC. Trustless Work V1 **single-release** stays the escrow.

At the end of 30 days, if the Week 1 gate passes:

- Both parties agree three judge addresses **before funding**.
- Judges accept and vote with their own wallets.
- Two matching votes finalize; otherwise a pre-agreed fallback (or a joint settlement before expiry).
- The dispute contract’s `C…` address is the escrow’s `disputeResolver`.
- Anyone may submit the execution transaction; the contract invokes TW `resolve_dispute` only with the finalized decision or the fallback.
- No Thalos admin, pause, or upgrade function.
- No Thalos-controlled resolver key. Nest does not hold an S-key and is not the resolver.

If the Week 1 gate **fails**, stop. Any substitute requires **written agreement with the Chapter Lead**. A backend executor is **not** an equivalent decentralized solution (SOW §4.5).

---

## 2. Roles (this sprint)

| Who | What |
| --- | --- |
| Payer / provider | Agree the panel, permitted outcomes, deadline and fallback **before funding**. Approve the case config. May jointly settle before expiry. Cannot vote. |
| Three judges | Distinct `G…` addresses chosen by the parties. Each `accept`s and casts **one** wallet-signed vote. |
| Anyone | May submit `execute` (pays the network fee). Cannot change the outcome. |
| Thalos app / Nest | Convenience only: unsigned XDR, notifications, public page. No privileged dispute-contract account. |
| Trustless Work V1 | Custodies USDC. `disputeResolver` = this contract (if the gate passes). |

There is **no** on-chain admin. Thalos must not be able to add, remove or replace a judge for a live case.

---

## 3. Case rules (SOW §4.3)

### 3.1 Before funding

Record on-chain, then both parties approve:

- TW escrow id / contract address
- payer, provider
- three distinct judge addresses (none may be a party)
- permitted outcomes (full to provider, full to payer, and any partial splits agreed in advance)
- deadline
- fallback distribution (refund, provider payment, or a specified split)

The mechanism that binds these terms to funding is a **sprint VERIFY** (candidate: hash in TW `engagementId`). Not assumed to work until tested.

### 3.2 Voting

- Each judge: one vote, own wallet (`require_auth`).
- Two matching votes → decision is final.
- Deadline with no two matching votes → apply the pre-agreed fallback.
- Before expiry, both parties may jointly authorize a settlement.

### 3.3 Execution

Preferred path (gate must pass):

1. Anyone calls `execute(dispute_id)`.
2. Contract reads its own finalized outcome (or fallback / joint settlement).
3. In the same transaction it calls TW V1 `resolve_dispute` with distributions that match that outcome.
4. Distributions use the **on-chain escrow balance at execution**, not a backend-supplied figure. Document TW protocol fee, platform fee and rounding. `platformFee = 0` does **not** mean protocol fee is 0.
5. Single-release V1: distributions must sum **exactly** to current escrow balance; amounts must be positive (skip a zero leg).

Residual trust to disclose (SOW): the panel is party-agreed, not Sybil-resistant. TW `platformAddress` keeps its V1 powers (including raising a dispute on a funded escrow). After funding, V1 freezes existing properties except appending milestones — confirm `disputeResolver` cannot be swapped post-fund.

### 3.4 What TW still does (do not forget)

V1 `disputeResolver` **cannot raise** a dispute. Parties (or another allowed role, not the resolver) must mark the escrow disputed on TW. This contract then resolves.

---

## 4. Week 1 gate (Days 1–7) — hard

Attempt on **testnet**:

1. Deploy this (or a minimal stub) contract → `C…`.
2. Create a TW V1 single-release escrow with `disputeResolver = C…`. If the TW **API** rejects a contract address, deploy through the escrow factory **directly**.
3. Open a dispute on that escrow (party wallet, not the resolver).
4. Have the dispute contract invoke `resolve_dispute`.
5. Confirm distribution + fees on-chain.

**Evidence:** tx hashes, or a written failure report, to the Chapter Lead.

Decision:

| Result | What we do |
| --- | --- |
| A — `C…` works as resolver and can `resolve` | Continue D2 as written |
| B — TW `require_auth` works via `__check_auth` custom account, but not as a normal invoker | Only if A fails; more audit surface; still no Thalos G-key |
| Fail | Written agreement with Chapter Lead. **Do not** fall back to Lea/Nest executor and call it equivalent |

Do **not** wait for the full panel contract to run this gate. A stub that can call `resolve_dispute` is enough for Week 1.

---

## 5. Deliverables vs calendar

| When | SOW | Output |
| --- | --- | --- |
| Week 1 (d1–7) | Spec + gate | This SPEC + hashes / failure report |
| Week 2 (d8–14) | D1 | Panel, accept, vote, deadline, fallback, settlement. Tests (unauthorized vote, duplicate vote, alter-after-final). Testnet deploy. Milestone 1 ($1,800) |
| Week 3 (d15–21) | D2 | Execute through resolver if gate passed. Negative tests: unauthorized execute that would change the split; no `withdraw_remaining_funds` path. Milestone 2 ($1,700) |
| Days 22–30 | D3 | Public verification page, one full testnet demo, test report, OSS integration guide. Milestone 3 ($1,500) |

---

## 6. Current repo

Layout is unchanged (`contract.rs` + `core/` + `storage/` + tests). The November role model is gone: `__constructor` takes no admin/executor.

What is in this tree today:

- `configure` stores escrow, parties, **three judges**, allowed shares, deadline, fallback. Both parties `approve`.
- Judges `accept_seat` and `vote`. Two matching votes, joint `settle`, or `apply_fallback` after the deadline lock the outcome.
- `execute` returns `EscrowInvokeNotWired` until the Week 1 TW `C…` gate (#4) lands.
- Shares are still the 0/25/50/75/100 enum. Finer splits (bps summing to 10000) are a later ticket.
- Judges are set in `configure` (SOW: before funding). Filling seats after fund is **not** in this tree; that waits on written Chapter Lead confirmation (#15).

---

## 7. TW V1 facts (do not mix V2)

- Production Thalos escrow is **V1**. Do not mix V2 role arrays.
- `disputeResolver` executes resolution only; it cannot raise a dispute.
- Single-release `resolve_dispute`: positive amounts, max 50, sum **exactly** to current balance.
- `update-escrow`: only current `platformAddress`; cannot replace `platformAddress`. After funding, existing properties are frozen (append milestones only).
- API examples for `disputeResolver` are `G…`. Whether a `C…` is accepted is the gate, not a documented guarantee.
- `trustline.address` is the issuer `G…`, not the escrow `C…`.

---

## 8. Honest limits (say them in the demo)

- Three wallets ≠ three independent people.
- Last-revealer / steering of *when* to fund is not in scope (panel is chosen by the parties, not drawn at random).
- Evidence files stay off-chain; the contract stores hashes if we include them at all. Public page is read-only.
- Immutable contract: bugs need a new deploy; new escrows point at the new `C…`.
- Instaward ≠ audit ≠ mainnet.
