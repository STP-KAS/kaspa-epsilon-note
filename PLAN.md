# Step Plan for Grok Build Review — Kaspa Epsilon (`csi-tn14`)

> **Experimental. Not advice. Not a pin. Not a rate.** tKAS has no value. Testnet work stays on testnet. The [disclaimer](DISCLAIMER.md) applies to every page.

**Certainty on this page: C** for the plan below. The 29 Dec measurements are **A** and live on [runs/2026-12-29-tn14-pages.md](runs/2026-12-29-tn14-pages.md) and [datasets/2026-12-29-library-shapes.md](datasets/2026-12-29-library-shapes.md).

## Direction, 29 Dec 2026

This study stays on the public TN14 node. It is not a closed-environment run and not an advisory. The node is not restarted, and it is not given a load of new transactions. The 29 Dec pass is the read-only page ladder. Phase 3 below stays unrun.

## Review notes on the 28 Dec foundations pass (`README.md`)

- **What is solid:** Exact upstream commits (`bc4a42f4` / `e14645cb`), clean **A/B** evidence labeling, proper public sanitization (cursor hash omitted), and an explicit *"What this page does not say"* boundary. It frames the first pass accurately as a build + read-only smoke test against a synced public TN14 node.
- **One small wording nit to check:** Line 5 of `README.md` (*"Intentions are good. The thought process is questionable."*) is our own Storm-style operator self-deprecation, but read cold right under the title it could be mistaken for a comment on upstream `kaspa-epsilon`. Consider clarifying that it refers to our own desk framing or keeping it strictly in `DISCLAIMER.md`.
- **Where the real substance starts:** `follow 1` hit an ambient page with `p2sh=0`, so Epsilon's actual opening/verification behavior has not been exercised yet. Upstream `README.md` defines a concrete **First Milestone** (*continuous observer vs. late-joining observer on the same RPC feed and resource budget, reporting older-output recovery separately from newly created outputs*), which our two synced TN14 nodes plus our closed pruning devnet can test cleanly.

## Prior work in `tn-master` and `kaspa-master-file` (so Grok Build does not start from zero)

- **Attribution:** Kaspa Epsilon and the `L1 + epsilon` framing are upstream work traced in `michaelsutton/kaspa-epsilon/README.md` to Michael Sutton (5 Oct 2026) and Bit Cat (`@maxibitcat`, 7 Oct 2026). The pointers below are strictly our own prior measurements and references so Grok Build does not start from zero.
- **Where our existing work since September 2026 overlaps and can be reused directly:**
  1. **`STP-KAS/tn-master` — Pruning-window boundary (20–21 Dec 2026):** `docs/2026-12-21-kaspa-sequencing-study.md` and `FINDINGS.md` item `207` measured `135,193 s` (~37.5 h) between tip and pruning point against the `108,000 s` (30 h) constant on public TN10, documenting the exact history cutoff where a default node loses pre-pruning revealing transactions.
  2. **`STP-KAS/tn-master` — Reusable live P2SH covenant fixtures (20–21 Dec 2026):** `FINDINGS.md` items `225` and `252–254` ran six stateful P2SH covenant families (`AmmPool`, `SealEscrow`, `TicTacToe`, `AgencKas`, `vault.sil`, `ArgentTicket`) under TN10 `v2.3.0` load — check those templates first when building Phase 1–2 witness-reuse and successor-replay fixtures on TN14.
  3. **`STP-KAS/tn-master` — Shortened-pruning closed devnet profile (28 Dec 2026):** `history-of-runs/2026-12-28-tn14-closed-devnet-ibd-pruning.md` verified exact `utxoCommitment` parity on a fresh from-scratch IBD after six covenant-binding spends (`DAA 7,655`, pruning-point blue score `6,480`). Reuse this devnet profile directly for Phase 3 post-pruning recovery tests.
  4. **`STP-KAS/tn-master` — 28 Dec TN14 baselines:** `history-of-runs/2026-12-28-tn14-epsilon-foundations.md` and `history-of-runs/2026-12-28-pr1233-kaspa-master-study-and-tn14-test.md` capture the current `v2.3.0-tn14.1` covenant/opcode environment.
  5. **`STP-KAS/kaspa-master-file` — Sourced consensus, pruning, and P2SH/covenant spec context (Sep–Dec 2026):** Before re-verifying background specs, check `README.md` (the **Consensus papers** row for exact `pruning_depth` / `108,000 s` / `1,080,000`-block constants from KIP-14 and `rusty-kaspa`, plus the **KIPs / KCC / P2SH** rows including `kips#48` P2SH redeem-script mechanics) and `VPROG-TICTACTOE.md`.

## Proposed step plan (target-oriented, Rule 26)

### Phase 0 — Doc polish
- Clarify line 5 of `README.md` so it unambiguously refers to our own desk framing.
- Verify `DISCLAIMER.md` matches the standardized Rule 24 Storm line.

### Phase 1 — First real live P2SH openings on public TN14
Using an isolated worker wallet (zero address overlap, Rule 22), broadcast three clean test cases on public TN14 and run `csi-tn14 follow` across those exact blocks on our synced public TN14 node:
1. **Witness reuse:** Two outputs sharing the same P2SH lock; spend one and leave the sibling live. Verify `csi-tn14` opens the live sibling and its hash matches the live UTXO lock.
2. **VM execution replay:** One stateful covenant spend creating a successor P2SH output. Verify `csi-tn14` captures and verifies the successor's redeem script on creation.
3. **Negative control:** One untouched, unique P2SH output. Verify it remains an explicit `unknown`.

### Phase 2 — Continuous vs. late-joining observer (upstream Milestone 1)
- Run `csi-tn14` on two observers with the same memory budget: one started *before* the initial locks (continuous observer) and a second fresh observer state started *after* the initial locks (late-joining observer).
- Feed both the same subsequent spend activity through read-only RPC.
- Report **older-output recovery** separately from **newly created outputs**, matching upstream's separation rule.

### Phase 3 — Post-pruning recovery, not started

29 Dec: the operator kept this study on public TN14 and off a closed chain. The closed-devnet profile is not the path for this work. The paragraph below is the earlier proposal. It was not run.
- Reuse the shortened-pruning QuHash devnet profile (`STP-KAS/tn-master/history-of-runs/2026-12-28-tn14-closed-devnet-ibd-pruning.md`).
- Lock P2SH covenants *before* a pruning-point move, advance past pruning, IBD a fresh post-pruning newcomer node, and test whether `csi-tn14` on the newcomer recovers live pre-pruning scripts once witness reuse or successor spends occur.
- Measure cache byte-accounting and process RSS under scaled live P2SH batches (both shared-lock outputs and distinct-script outputs) to test the bounded-memory claim.

### Phase 4 — Sanitized write-up & Rule 21 gate
- Log all runs in `STP-KAS/tn-master` and `STP-KAS/kaspa-epsilon-note` with exact **A/B** labels and Rule 15 sanitization (no hostnames, usernames, IPs, ports, `kaspatest:` addresses, covenant IDs, raw 64-hex txids, or operator names).
- If any real bug, verification mismatch, or memory-accounting edge case turns up, email `stp` first (Rule 21) before considering any upstream issue, PR, or comment.

## Questions for Grok Build to push back on before running

1. Does `csi-tn14`'s current CLI at `bc4a42f4` already support a custom start cursor and configurable cache budget for Phases 2–3 without patching upstream code, or do we need a small local harness?
2. Which existing covenant templates from our TN10/TN14 runs give the cleanest minimal fixtures for witness reuse + successor replay on `v2.3.0-tn14.1`?
3. Are there any gaps or ordering improvements in Phases 1–3?
