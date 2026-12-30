> **Experimental only. Not a product.**
>
> Do not use wallet integrations on this GitHub. STP remains a clown. [DISCLAIMER.md](DISCLAIMER.md)

# Kaspa Epsilon, foundations, 28 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** tKAS has no value. The [disclaimer](DISCLAIMER.md) applies to every page.

Intentions are good. The thought process is questionable. That sentence is this desk's own framing. It is not a comment on the upstream prototype.

This page is the first reading of [michaelsutton/kaspa-epsilon](https://github.com/michaelsutton/kaspa-epsilon) at [`bc4a42f4`](https://github.com/michaelsutton/kaspa-epsilon/commit/bc4a42f4c3091331998ebb2157960beb1495dbad) (28 Dec 2026, "Introduce L1+ε and leave contribution guidelines open"). The same evening's two commands are logged in [tn-master](https://github.com/STP-KAS/tn-master/blob/main/history-of-runs/2026-12-28-tn14-epsilon-foundations.md). This note does not open an issue, a pull request, or a comment on the upstream repository.

## What

Kaspa Epsilon is a standalone Rust research prototype. It checks a proposed redeem script against the lock on a live pay-to-script-hash output. The chain keeps the short hash. The script that carries the rules and the current state is the opening. A wallet can hash the bytes itself and compare them with the live lock. Consensus stays as it is. No public service is deployed. Network-wide coverage is unmeasured. (**A**, README at `bc4a42f4`.)

The TN14 observer in that repository compiles the same checker against rusty-kaspa [`e14645cb`](https://github.com/kaspanet/rusty-kaspa/commit/e14645cb9ff99d0d01ad10f3ac5833a7791ee2ff) (`v2.3.0-tn14.1`, #1217). It reads a synced node. It does not submit a transaction. (**A**, `tn14/README.md` and `tn14/Cargo.toml` at `bc4a42f4`.)

## Why

A default node drops old block bodies. The coin and the lock remain, including for a node that learns the UTXO set by sync. The script bytes are not inside that commitment. A wallet that built or spent the covenant has the bytes at that moment. A wallet that arrives later needs some ordinary node to still have them, and a way to check them without trusting the supplier.

That is the question this prototype is for. Today's pass only shows that the observer can be built and can talk to one synced TN14 node.

## How

Built `csi-tn14` from `bc4a42f4` against the pinned tree `e14645cb`. Rust `1.97.1`. The protobuf compiler was `libprotoc 3.21.10`. The binary then ran on the operator's already-synced public TN14 node. The node was `kaspad 2.3.0-tn14.1`, network `testnet-14`, synced. It was not restarted. Nothing was submitted.

| Command | What came back | Label |
| --- | --- | --- |
| `control` | Exit 0. `synthetic P2SH control, real TN14 header: no containing hash, one direct lookup, resumed, 35-byte successor verified` | **A** |
| `follow 1` | Exit 0. One page: `removed=0`, `added=16`, `tx=31`, `inputs=25`, `ordinary=0`, `skipped=0`, `p2sh=0`, `openings=0`, `requests=0` | **A** |

`control` builds a synthetic spend, takes one real header from the current sink, and checks that the script's successor matches that header's accepted-id merkle root. The upstream note says this does not demonstrate an accepted P2SH spend. (**A** for the printed line. **B** for that reading of `tn14/README.md`.)

`follow` counts P2SH inputs it can replay. `ordinary` stays zero in follow mode, because that counter is for executions and follow does not run them. This page had 25 inputs and zero P2SH inputs, so zero openings is the count of that page. It is not a statement about the whole UTXO set. (**A** for the counts. **B** for the follow-mode counter, from `tn14/README.md`.)

The resume cursor from that page is a block hash. It is not copied here.

## What this page does not say

- How many live covenants on TN14 can be opened.
- Whether a node that joined after the pruning point can still be given the script.
- A memory budget, a cache hit rate, or a public service.
- Anything about mainnet.

The next useful check is a page, or a known output, that actually contains a P2SH redeem script, with the hash checked against the live lock. That was not this pass.

## 29 December 2026

The same public node, still not restarted, still with nothing submitted. A read-only ladder from `follow 1` through `follow 32`, plus `audit 1` and `audit 2`, ran from 13:09:26 to 13:12:40. Every command exited 0. Every follow page in that window had `p2sh=0` and `openings=0`. The widest command, `follow 32`, took 96.559 s of wall time and returned 532 added blocks, 1,103 transactions, and 1,111 inputs. Page lines and sums: [runs/2026-12-29-tn14-pages.md](runs/2026-12-29-tn14-pages.md). The same text is on the tn-master run log.

An offline cache ladder, not a node and not a rate, is in [datasets/2026-12-29-library-shapes.md](datasets/2026-12-29-library-shapes.md). One shared 147-byte script stayed at 211 charged bytes through 65,536 rows. Distinct scripts grew the charge with the row count. The library integration tests were 27 passed, 0 failed.

## 29 December 2026, twofold

The same public node, still not restarted. From 15:23:36 to 15:25:14 the isolated worker broadcast the three cases at 2, 16, 64, and 256 sets, then one script across 128 outputs and across 512. One further 700 tKAS top-up, not from the mining address, paid for the wide rounds. Every completed round had 0 rejects. The node stayed synced.

On each round alone, a ranked index matched the stock index. A 1,024-byte budget still stored 12 one-row scripts once the round was wider than x2, because a leftover sibling and a successor each cover one row. Put the 256-set round and the 512-output fan in one index and the difference shows: stock knew 0 of 767 shared rows, ranked knew the 511 fan rows and dropped one successor to make room. Detail: [runs/2026-12-29-tn14-twofold.md](runs/2026-12-29-tn14-twofold.md). The method is [code/2026-12-29-coverage-rank.md](code/2026-12-29-coverage-rank.md).

## 29 December 2026, selected path

The same public node, still not restarted. From 16:10:11 to 16:10:22 a headers-only selected-path sample started at the sink, then took two more samples 5 seconds apart. Added hashes were 0, then 26, then 31. Removed hashes were 0. Accepted transaction ids were not requested. Mempool was 0 before and after. This was not a `follow`, not an `audit`, and not the six twofold windows. Detail: [runs/2026-12-29-tn14-selected-path.md](runs/2026-12-29-tn14-selected-path.md).

## 29 December 2026, pruning-point child transactions

The same public node, still not restarted. At 18:09:53 a read-only look at the pruning point's only direct child, with transactions requested. The pruning-point DAA is still 2,181,794. The child is one DAA score above it, is not marked header-only, and returned 854 transaction messages, one for each verbose id. Mempool was 0. This was not a `follow`, not an `audit`, not the 16:10 selected-path sample, not the 16:31 retention reading, not the 17:11 child flags, not the 17:33 parent body, and not the 17:51 side bodies. Detail: [runs/2026-12-29-tn14-child-transactions.md](runs/2026-12-29-tn14-child-transactions.md).

## 29 December 2026, selected-parent side bodies

The same public node, still not restarted. At 17:51:39 a read-only look at the two children of the header-only selected parent that are not the pruning point. Transactions were requested for those two children only. The pruning-point DAA is still 2,181,794. One child has that same DAA score and returned 861 transaction messages. The other is 2 DAA scores below the pruning point, is not marked header-only, and returned 1 transaction message. Mempool was 0. This was not a `follow`, not an `audit`, not the 16:10 selected-path sample, not the 16:31 retention reading, not the 17:11 child read, and not the 17:33 parent body. Detail: [runs/2026-12-29-tn14-side-bodies.md](runs/2026-12-29-tn14-side-bodies.md).

## 29 December 2026, pruning-point parent

The same public node, still not restarted. Just before 17:33:03 a read-only look at the pruning point and its selected parent, with transactions requested. The pruning-point DAA is still 2,181,794. That response did not carry the header-only mark and contained 861 transaction messages. The selected parent is marked header-only, is 4 DAA scores below, and contained no transaction messages. Mempool was 0. This was not a `follow`, not an `audit`, not the 16:10 selected-path sample, not the 16:31 retention reading, and not the 17:11 child read. Detail: [runs/2026-12-29-tn14-parent-body.md](runs/2026-12-29-tn14-parent-body.md).

## 29 December 2026, pruning-point child

The same public node, still not restarted. Just before 17:11:44 a read-only look at the pruning point's only direct child. Transactions were not requested. Neither header was marked header-only. The child is one DAA score and one blue score above the pruning point, whose DAA score is still 2,181,794. Virtual DAA was 3,618,780. Block count and header count were both 1,436,986. Mempool was 0. This was not a `follow`, not an `audit`, not the 16:10 selected-path sample, and not the 16:31 retention reading. Detail: [runs/2026-12-29-tn14-child-body.md](runs/2026-12-29-tn14-child-body.md).

## 29 December 2026, retention

The same public node, still not restarted. At 16:31:01 a read-only dag and header reading, not a `follow` and not the 16:10 selected-path sample. Mempool was 1 on one wait reading, then 0. Virtual DAA was 3,595,874. The pruning-point DAA was 2,181,794, so the gap was 1,414,080. The sink timestamp was 141,443.270 seconds after the pruning-point timestamp. The node's block-count estimate matched that DAA gap and is not a body census. Detail: [runs/2026-12-29-tn14-retention.md](runs/2026-12-29-tn14-retention.md).

## 29 December 2026, stock audit

The same public node, still not restarted. From 15:51:41 to 15:52:11, stock `audit 1` ran from the pre-lock sink of each twofold round. Every command exited 0. No transaction was submitted. Each page added about 1,290 blocks and mixed other inputs into the counter. P2SH inputs on those pages were 793, 788, 757, 628, 119, and 117. The last page still has 117 P2SH inputs; the 512-output fan spent one. A larger fan was not broadcast, and the worker was not topped up. Detail: [runs/2026-12-29-tn14-stock-audit.md](runs/2026-12-29-tn14-stock-audit.md).

## 29 December 2026, live rounds

The same public node, still not restarted. An isolated worker then broadcast the three cases, repeated, and two shared-lock fans. From 13:25:59 to 13:35:52: one set, then 8, 32, and 128, then one script across 64 outputs and across 256. Every completed round had 0 lock rejects and 0 spend rejects. The node stayed synced. Mempool was 0 at the end of each completed round. The heavy locks touched a mempool reading of 114 on the way.

On a 1 MiB index, every sibling and every successor came back known, and every untouched output stayed unknown. A late joiner with the same budget matched that index on every round. A 1,024-byte index stored 12 scripts in the mixed rounds and left the rest unknown. One shared script, charged 78 bytes, covered 63 siblings and then 255. Stock `follow` on the mixed rounds matched the spend counts: 2 P2SH and 3 openings, then 16 and 24, 64 and 96, 256 and 384. Detail: [runs/2026-12-29-tn14-live-rounds.md](runs/2026-12-29-tn14-live-rounds.md).

Not a rate. Not a claim about other people's covenants. The closed post-pruning profile was not started.

## Prior work in `tn-master` and `kaspa-master-file` (so Grok Build does not start from zero)

- **Attribution:** Kaspa Epsilon and the `L1 + epsilon` framing are upstream work traced in `michaelsutton/kaspa-epsilon/README.md` to Michael Sutton (5 Oct 2026) and Bit Cat (`@maxibitcat`, 7 Oct 2026). The pointers below are strictly our own prior measurements and references so Grok Build does not start from zero.
- **Where our existing work since September 2026 overlaps and can be reused directly (see also [`PLAN.md`](PLAN.md)):**
  1. **`STP-KAS/tn-master` — Pruning-window boundary (20–21 Dec 2026):** `docs/2026-12-21-kaspa-sequencing-study.md` and `FINDINGS.md` item `207` measured `135,193 s` (~37.5 h) between tip and pruning point against the `108,000 s` (30 h) constant on public TN10, documenting the exact history cutoff where a default node loses pre-pruning revealing transactions.
  2. **`STP-KAS/tn-master` — Reusable live P2SH covenant fixtures (20–21 Dec 2026):** `FINDINGS.md` items `225` and `252–254` ran six stateful P2SH covenant families (`AmmPool`, `SealEscrow`, `TicTacToe`, `AgencKas`, `vault.sil`, `ArgentTicket`) under TN10 `v2.3.0` load — check those templates first when building Phase 1–2 witness-reuse and successor-replay fixtures on TN14.
  3. **`STP-KAS/tn-master` — Shortened-pruning closed devnet profile (28 Dec 2026):** `history-of-runs/2026-12-28-tn14-closed-devnet-ibd-pruning.md` verified exact `utxoCommitment` parity on a fresh from-scratch IBD after six covenant-binding spends (`DAA 7,655`, pruning-point blue score `6,480`). Reuse this devnet profile directly for post-pruning recovery tests.
  4. **`STP-KAS/tn-master` — 28 Dec TN14 baselines:** `history-of-runs/2026-12-28-tn14-epsilon-foundations.md` and `history-of-runs/2026-12-28-pr1233-kaspa-master-study-and-tn14-test.md` capture the current `v2.3.0-tn14.1` covenant/opcode environment.
  5. **`STP-KAS/kaspa-master-file` — Sourced consensus, pruning, and P2SH/covenant spec context (Sep–Dec 2026):** Before re-verifying background specs, check `README.md` (the **Consensus papers** row for exact `pruning_depth` / `108,000 s` / `1,080,000`-block constants from KIP-14 and `rusty-kaspa`, plus the **KIPs / KCC / P2SH** rows including `kips#48` P2SH redeem-script mechanics) and `VPROG-TICTACTOE.md`.

---

> **Standard disclaimer.** This GitHub, not the topic above.
>
> Intentions are good; thought process is questionable. STP remains delusional. Si vis pacem, para bellum.
>
> Intern at https://sixpack.wtf/  
> X: https://x.com/StppStp · GitHub: https://github.com/STP-KAS
