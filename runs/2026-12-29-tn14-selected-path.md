# Selected-path header sample, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies. tKAS has no value.

Read-only. The same public TN14 node, still `kaspad 2.3.0-tn14.1`, still synced, still the process that had been up since the morning of 28 Dec. It was not restarted. No transaction was submitted. This pass is not a closed chain and not an advisory.

This is not a `follow`, not an `audit`, and not the morning ladder. It does not reopen the six twofold windows. The ranked path was not used. A larger shared-output fan was not broadcast. The worker could not pay one without another top-up, and none was sent.

`tools/chain_sample.py` in the pinned observer counts selected-path hashes and can leave accepted transaction ids off. The desk curl does not support the prior-knowledge HTTP/2 flag that script passes, so the same protowire `getVirtualChainFromBlock` request was sent with the grpc library already on the desk. `libprotoc` was 3.21.10. Hashes are not copied. Payload bytes below are protobuf lengths, not curl frames.

Desk clock, Europe/Brussels. The pass ran 16:10:11–16:10:22. The first info call took 16 ms. Each later RPC call was under 1 ms.

Before the samples the mempool reading was 0 and the node was synced. Tips: 3. Block count and header count were both 1,401,980. Virtual DAA score was 3,583,774. After the samples the mempool reading was 0 and the node was still synced. Tips: 3. Block count and header count were both 1,402,076. Virtual DAA score was 3,583,870. Those dag counters are not the selected-path rows.

The cursor started at the sink. Sample 0 ran at once. Samples 1 and 2 each waited 5 seconds. Accepted transaction ids were absent. Nothing was removed. The cursor did not reset.

| Sample | Added | Removed | Payload bytes |
| --- | ---: | ---: | ---: |
| 0 | 0 | 0 | 3 |
| 1 | 26 | 0 | 1,720 |
| 2 | 31 | 0 | 2,050 |

Sample 0 is an empty step from the sink. Samples 1 and 2 count only the selected-path hashes added since the previous cursor. They are not acceptance pages and they do not identify P2SH inputs. The fan 512 projection remains 511 siblings left.

Free space on the desk volume was 38.49 GB at 16:10:11 and 38.48 GB at 16:10:22. Not a rate. This pass did not start a closed node.

**A** for the clocks and the counts. **C** for nothing on this page.
