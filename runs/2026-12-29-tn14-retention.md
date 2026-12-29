# Retention reading, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies. tKAS has no value.

Read-only. The same public TN14 node, still `kaspad 2.3.0-tn14.1`, still synced, still the process that had been up since the morning of 28 Dec. It was not restarted. No transaction was submitted. This pass is not a closed chain and not an advisory.

This is not a `follow`, not an `audit`, not the morning ladder, and not the 16:10 selected-path header sample. It does not reopen the six twofold windows. It does not call `getVirtualChainFromBlock`. The ranked path was not used. A larger shared-output fan was not broadcast. The worker could not pay one without another top-up, and none was sent.

Desk clock, Europe/Brussels, 16:31:01. The node was synced on every info call. One info call during the short wait read mempool 1. The next two, 0.3 seconds apart, read 0, and the call after the block reads also read 0. Tips were 2. Virtual parents were 1.

The dag call took 2.454 ms and returned a 384-byte protobuf message. Block count and header count were both 1,414,080. Virtual DAA score was 3,595,874. Past median time was 1,798,558,105,816. Those two counts are the node's own estimate from the retention root, not a census of stored bodies. On this call the estimate matched the DAA gap below.

The pruning-point header call took 9.468 ms and returned 62,957 bytes. Transactions were not requested, and the response had no transaction group. That block's header was not marked header-only. Its timestamp was 1,798,416,817,694, its DAA score was 2,181,794, and its blue score was 2,160,002. The sink header call took 0.723 ms and returned 3,599 bytes, also with no transaction group, and that header was not marked header-only either. The sink timestamp was 1,798,558,260,964, its DAA score was 3,595,873, and its blue score was 3,572,225. Hashes are not copied. The byte counts are protobuf message lengths.

| Gap | Value |
| --- | ---: |
| Virtual DAA minus pruning-point DAA | 1,414,080 |
| Sink DAA minus pruning-point DAA | 1,414,079 |
| Sink blue score minus pruning-point blue score | 1,412,223 |
| Past median time minus pruning-point timestamp | 141,288,122 ms |
| Sink timestamp minus pruning-point timestamp | 141,443,270 ms |

The sink timestamp is 141,443.270 seconds after the pruning-point timestamp, which is 39 hours, 17 minutes, and 23.270 seconds. The past-median gap is 141,288.122 seconds. The header-only flag on these two blocks does not say whether older blocks still have bodies.

In the pinned rusty-kaspa tree `e14645cb`, the pruning duration constant is 108,000 seconds. At 10 per second that constant is 1,080,000 DAA scores. Multiplying the measured DAA gap by the 100 ms target interval gives 141,408 seconds. The sink timestamp gap is 35.270 seconds longer than that product. Not a rate. The constant is not this measurement.

The node's block-count estimate is virtual DAA minus the retention-root DAA. It matched 1,414,080, so the retention-root DAA and the pruning-point DAA were the same score on this call. The estimate does not include non-DAA blocks, and it does not include headers kept only in the pruning proof. Equal header and block counts mean the estimator's header side was not above the virtual DAA. That happens when the selected-tip DAA is missing or is not above the virtual DAA. It is not a count of header-only blocks.

A metrics call took 3.102 ms and matched the dag counters: block count, header count, virtual DAA, tips 2, and mempool 0. The node-reported resident set was 3,109,490,688 bytes. The process working set was 2,968.1 MB. Free space was 38.47 GB. Not a rate.

The fan 512 projection remains 511 siblings left. This pass did not start a closed node.

**A** for the clocks and the counts. **B** for the 108,000-second constant, the 100 ms target, and the meaning of the block-count estimate. **C** for nothing else on this page.
