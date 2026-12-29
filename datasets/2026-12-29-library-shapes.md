# Offline shape ladder, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies.

This page does not talk to a node. It is the cache accounting inside [michaelsutton/kaspa-epsilon `bc4a42f4`](https://github.com/michaelsutton/kaspa-epsilon/commit/bc4a42f4c3091331998ebb2157960beb1495dbad), run on this desk as a debug build. Rust `1.97.1`. No transaction was built for a network. The public TN14 node was not used.

The upstream footprint example reads Linux procfs, so this desk ran the same shapes through a local counter that prints the library's own fields: known rows, charged bytes, file bytes, and elapsed milliseconds. Each line was checked by a second process that restored the file. A known row's script matched the lock on that row, or the process would have stopped.

`shared` is one 147-byte script behind every row. `small` is one 147-byte script per row. `large` is one 7,073-byte script per row. The budget's `max_script` is 8,192. The printed charge equals the script length plus 64, times the number of distinct scripts that were stored. That 64 is the example's fixed per-lock charge.

Desk clock. `initial` is the process that stored the scripts. `restore` is the fresh process that loaded the file.

| Clock | Shape | Rows | Budget MiB | Known | Charged | File | Initial ms | Restore ms |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 13:07:16 | shared | 16 | 1 | 16 | 211 | 41 | 5 | 1 |
| 13:07:16 | shared | 256 | 1 | 256 | 211 | 41 | 16 | 15 |
| 13:07:17 | shared | 4,096 | 8 | 4,096 | 211 | 41 | 219 | 204 |
| 13:07:23 | shared | 65,536 | 1 | 65,536 | 211 | 41 | 3,196 | 3,172 |
| 13:07:30 | shared | 65,536 | 64 | 65,536 | 211 | 41 | 3,179 | 3,185 |
| 13:07:30 | small | 16 | 1 | 16 | 3,376 | 104 | 4 | 1 |
| 13:07:30 | small | 256 | 1 | 256 | 54,016 | 552 | 22 | 27 |
| 13:07:31 | small | 4,096 | 8 | 4,096 | 864,256 | 11,134 | 320 | 375 |
| 13:07:33 | small | 16,384 | 64 | 16,384 | 3,457,024 | 47,377 | 1,223 | 1,523 |
| 13:07:45 | small | 65,536 | 64 | 65,536 | 13,828,096 | 191,989 | 5,184 | 6,306 |
| 13:07:45 | large | 16 | 8 | 16 | 114,192 | 117 | 31 | 32 |
| 13:07:46 | large | 256 | 8 | 256 | 1,827,072 | 1,012 | 454 | 562 |
| 13:07:50 | large | 1,024 | 64 | 1,024 | 7,308,288 | 5,204 | 1,970 | 2,314 |
| 13:08:08 | large | 4,096 | 64 | 4,096 | 29,233,152 | 21,567 | 8,012 | 9,325 |

Every stored row in this table was admitted. `missing_locks` was 0. `too_large` was 0. `full` was 0. One shared script stayed at 211 charged bytes from 16 rows through 65,536 rows. Distinct scripts grew the charge in step with the row count.

The 65,536-row large shape was started at 13:08:08 and stopped before it printed a line, so the machine running the public TN14 node would not sit under that allocation. It is not a result.

Library tests, same tree, after the page ladder: the library harness has 0 tests. Integration files passed 4 (`checkpoint`), 1 (`convergence`), 2 (`pipeline`), 7 (`probe`), 3 (`registry`), 5 (`seq_request`), and 5 (`service`). That is 27 passed, 0 failed. A further harness reported 0 tests. On that recount `checkpoint` printed 0.06 s and `pipeline` printed 0.01 s. The other files printed 0.00 s.

**A** for the table and the test counts. **C** for nothing on this page.

The live page ladder is [runs/2026-12-29-tn14-pages.md](../runs/2026-12-29-tn14-pages.md).
