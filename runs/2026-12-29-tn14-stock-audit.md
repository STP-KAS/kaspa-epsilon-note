# Stock audit of the twofold windows, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies. tKAS has no value.

Read-only. The same public TN14 node, still `kaspad 2.3.0-tn14.1`, still synced, still the process that had been up since the morning of 28 Dec. It was not restarted. No transaction was submitted. This pass is not a closed chain and not an advisory.

The broadcasts are [runs/2026-12-29-tn14-twofold.md](2026-12-29-tn14-twofold.md). `csi-tn14` is the same binary as the morning ladder, from [michaelsutton/kaspa-epsilon `bc4a42f4`](https://github.com/michaelsutton/kaspa-epsilon/commit/bc4a42f4c3091331998ebb2157960beb1495dbad). Each command is stock `audit 1`, started at that round's pre-lock sink. The tool waits 3 seconds before the page. Wall time includes that wait. Resume cursors are block hashes and are not copied. The ranked path was not used.

A larger shared-output fan was not broadcast. The worker could not pay one without another top-up, and none was sent.

Desk clock, Europe/Brussels. Every page printed `skipped=0`.

| Start | Anchor | Exit | Wall ms | Removed | Added | Tx | Inputs | Ordinary | P2SH | Openings | Requests | Paired | Paired inputs | Missing containing |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 15:51:41 | x2 | 0 | 5,250 | 0 | 1,290 | 3,923 | 3,344 | 2,551 | 793 | 1,131 | 0 | 8 | 14 | 8 |
| 15:51:46 | x16 | 0 | 5,267 | 0 | 1,282 | 3,907 | 3,419 | 2,631 | 788 | 1,124 | 0 | 4 | 4 | 4 |
| 15:51:51 | x64 | 0 | 5,235 | 2 | 1,288 | 3,874 | 3,378 | 2,621 | 757 | 1,077 | 0 | 5 | 4 | 5 |
| 15:51:56 | x256 | 0 | 5,186 | 0 | 1,283 | 3,671 | 3,163 | 2,535 | 628 | 884 | 0 | 5 | 6 | 5 |
| 15:52:02 | fan 128 | 0 | 4,913 | 0 | 1,295 | 2,911 | 2,351 | 2,232 | 119 | 119 | 0 | 7 | 11 | 7 |
| 15:52:07 | fan 512 | 0 | 4,828 | 1 | 1,299 | 2,890 | 2,298 | 2,181 | 117 | 117 | 0 | 4 | 3 | 4 |

Each first page added about 1,290 blocks. A later anchor still shares a long tail with the earlier page, and it drops accepts from before its own sink. The x64 page removed 2 blocks. The fan 512 page removed 1. These rows overlap. They are not one chain total.

On every page, ordinary plus P2SH plus skipped equals the input count.

The stock counter does not say which inputs are whose. Moving the anchor forward dropped P2SH inputs by 5, then 31, then 129, then 509, then 2. Openings dropped by 7, then 47, then 193, then 765, then 2. That is the shape of the earlier rounds leaving the window, not a private inventory. From the fan 128 anchor on, openings equalled P2SH inputs. The last page still has 117 P2SH inputs. This fan spent one output.

Paired lookups stayed in single digits. On each page the missing-containing count equalled the paired count. The morning note treats a missing containing hash as optional diagnostic metadata. (**A** for the counts. **B** for that reading.)

Free space on the desk volume was 37.49 GB at 15:51:41 and 37.49 GB at 15:52:11. Not a rate. The node stayed synced. A mempool reading after the pass was 0. The closed profile was not started.

**A** for the clocks and the page lines. **C** for nothing in the table.
