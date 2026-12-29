# Live TN14 rounds, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies. tKAS has no value.

The already-running public TN14 node stayed up. It reported `testnet-14`, `kaspad 2.3.0-tn14.1`, synced, on every check in this pass. It was not restarted. This pass is not a closed chain and not an advisory. No issue was opened on the upstream repository.

`csi-tn14` is the binary built from [michaelsutton/kaspa-epsilon `bc4a42f4`](https://github.com/michaelsutton/kaspa-epsilon/commit/bc4a42f4c3091331998ebb2157960beb1495dbad). The morning page ladder is [runs/2026-12-29-tn14-pages.md](2026-12-29-tn14-pages.md). Those pages had no P2SH input. This page is the afternoon, after an isolated worker broadcast the locks and the spends.

The run log in tn-master is [history-of-runs/2026-12-28-tn14-epsilon-foundations.md](https://github.com/STP-KAS/tn-master/blob/main/history-of-runs/2026-12-28-tn14-epsilon-foundations.md).

## What was broadcast

One new worker. It does not overlap the mining address. The mining address was not spent. The worker was funded with 500 tKAS from one idle output, and funded with another 500 tKAS when a later balance check still sat under its line. Both funding transactions were accepted.

Each mixed round is the three cases from the step plan, repeated:

1. **Witness reuse.** Two outputs, one redeem script. One is spent. The sibling stays.
2. **Successor.** A parent script pushes the successor script, runs `OpBlake2b`, drops the hash, and ends true. The spend creates one output locked to that successor.
3. **Negative.** One output with its own redeem script. Nothing spends it.

The two fan rounds are one redeem script, many outputs, and a single spend. The other outputs stay.

Outputs were 0.5 tKAS. Rejects on every completed round: 0 locks, 0 spends. Before the heavy round, two split attempts stopped while breaking the worker's own change into coins. They did not submit the covenant locks. The heavy round that completed is the one in the table.

Desk clock, Europe/Brussels, to the second.

| Round | Clock | Sets | Locks accepted | Spends accepted | Children seen | Sibling outputs left |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| little | 13:25:59–13:26:02 | 1 | 1 | 2 | 1 | 1 |
| small | 13:28:44–13:28:49 | 8 | 8 | 16 | 8 | 8 |
| medium | 13:30:53–13:30:57 | 32 | 32 | 64 | 32 | 32 |
| heavy | 13:33:43–13:33:52 | 128 | 128 | 256 | 128 | 128 |
| fan 64 | 13:34:55–13:35:01 | 64 outputs, 1 script | 64 | 1 |  | 63 |
| fan 256 | 13:35:39–13:35:52 | 256 outputs, 1 script | 256 | 1 |  | 255 |

During the heavy locks the mempool reading reached 114. It was 0 again at 13:33:51. The other completed rounds ended at mempool 0. Free space on the desk volume was 56.57 GB at 13:24:09 and 56.35 GB at 13:35:52. The same node process was still up, working set 3,529 MB. Not a rate.

## Stock `follow`

`follow` was started at the sink from before that round's locks. The tool still waits 3 seconds before each page. Resume cursors are block hashes and are not copied. Exit 0 on every command. Later pages of the mixed rounds had `p2sh=0` and `openings=0`.

| Round | Start | Command | Wall ms | Page 0 added | Page 0 tx | Page 0 inputs | Page 0 P2SH | Page 0 openings |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| little | 13:26 | `follow 8` | 25,175 | 174 | 369 | 254 | 2 | 3 |
| small | 13:28 | `follow 4` | 12,246 | 87 | 225 | 280 | 16 | 24 |
| medium | 13:30 | `follow 4` | 12,146 | 64 | 226 | 244 | 64 | 96 |
| heavy | 13:33 | `follow 4` | 12,265 | 148 | 689 | 684 | 256 | 384 |

The mixed-round page 0 counts match the spends. Two spends and three openings for one set: the shared redeem, the parent redeem, and the `OpBlake2b` successor. Times 8, 32, and 128, that is 16/24, 64/96, and 256/384.

The fan windows are not that clean. `follow 4` on the 64-output fan, wall 12,150 ms, printed P2SH inputs 9, 1, 2, and 2 across its four pages (14 openings). `follow 4` on the 256-output fan, wall 12,177 ms, printed 12, 1, 1, and 2 (16 openings). This round spent one output. The stock counter does not say which inputs are whose. The projection in the next section is this lock only.

## Projection

A local harness, not an upstream patch, walked the same blocks into the library `LiveIndex`. Two indexes start before the locks. At the sink after the locks and before the spends, a second pair is copied with the rows kept and the openings cleared. That pair is the late joiner. Both then see the spends. One budget is 1 MiB. The other is 1,024 bytes. Both use max script 8,192 and grace 8. `csi-tn14` itself has no budget flag. It does accept `follow COUNT` and an optional start hash. That answers the first question in [PLAN.md](../PLAN.md): the cursor is already there, the budget is not.

`stored` is an opening admitted for a live lock. `full` is an opening that did not fit. `unanchored` is an opening whose lock had no live row, which is the parent after it was spent. `mismatch` is a stored script whose hash is not the live lock. There were none.

| Round | Index | Shared live / known | Child live / known | Negative live / unknown | Stored | Full | Unanchored | Charged bytes | Rows |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| little | 1 MiB and 1,024, both observers | 1 / 1 | 1 / 1 | 1 / 1 | 2 | 0 | 1 | 168 | 3 |
| small | 1 MiB, both observers | 8 / 8 | 8 / 8 | 8 / 8 | 16 | 0 | 8 | 1,328 | 24 |
| small | 1,024, both observers | 8 / 4 | 8 / 8 | 8 / 8 | 12 | 4 | 8 | 996 | 24 |
| medium | 1 MiB, both observers | 32 / 32 | 32 / 32 | 32 / 32 | 64 | 0 | 32 | 5,376 | 96 |
| medium | 1,024, both observers | 32 / 0 | 32 / 12 | 32 / 32 | 12 | 52 | 32 | 1,008 | 96 |
| heavy | 1 MiB, both observers | 128 / 128 | 128 / 128 | 128 / 128 | 256 | 0 | 128 | 21,248 | 384 |
| heavy | 1,024, both observers | 128 / 0 | 128 / 12 | 128 / 128 | 12 | 244 | 128 | 996 | 384 |
| fan 64 | both budgets, both observers | 63 / 63 |  |  | 1 | 0 | 0 | 78 | 63 |
| fan 256 | both budgets, both observers | 255 / 255 |  |  | 1 | 0 | 0 | 78 | 255 |

Parent rows left live: 0 in every mixed round. Replay failures: 0. The late joiner matched the continuous index on every row of this table. Same budget, same spends.

On the 1 MiB budget every sibling and every successor was known, and every untouched output stayed unknown. On the 1,024-byte budget the small round stored 12 scripts (8 successors and 4 siblings) and returned Full for 4. The medium and heavy rounds stored 12 successors and no siblings. The fan rounds stored the one shared script, 78 bytes, and every remaining sibling was known. One opening covered 63 rows, then 255 rows. The 1,024-byte budget held that single script.

The library's record charge is 64 bytes plus the script length. (**B**, `src/live/mod.rs`.) Dividing the charged bytes by the stored count gives one size per round: 84, 83, 84, 83, and 78. The remainders after 64 are 20, 19, 20, 19, and 14.

## What this page does not say

- A throughput. The heavy submits finished in the seconds above. That clock is not a network rate.
- How many other live covenants on TN14 can be opened. The stock fan pages included P2SH inputs that this projection does not claim.
- A post-pruning newcomer. The closed profile in Phase 3 of the step plan was not started. The public node was left running.
- A bug. Every stored script matched its live lock. Nothing here is an upstream report.

**A** for the clocks, the accept counts, the `follow` lines, and the index rows. **B** for the 64-byte record charge and for `follow` leaving `ordinary` at 0. **C** for nothing in the tables.
