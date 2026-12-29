# Pruning-point parent body, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies. tKAS has no value.

Read-only. The same public TN14 node, still `kaspad 2.3.0-tn14.1`, still synced, still the process that had been up since the morning of 28 Dec. It was not restarted. No transaction was submitted. This pass is not a closed chain and not an advisory.

This is not a `follow`, not an `audit`, not the morning ladder, not the six twofold windows, not the 16:10 selected-path header sample, not the 16:31 retention reading, and not the 17:11 pruning-point child. It does not call `getVirtualChainFromBlock`. The sink was not read. The child was not read. The ranked path was not used. A larger shared-output fan was not broadcast. The worker was not topped up.

Desk clock, Europe/Brussels, the block reads finished just before 17:33:03. The node was synced on every call. Mempool was 0 before the block reads and 0 after. Tips were 2. Virtual parents were 2.

The server call took 2.413 ms. The info call took 1.551 ms. The dag call took 1.778 ms. Block count and header count were both 1,449,830. Virtual DAA score was 3,631,624. Past median time was 1,798,561,800,522. Those two counts are the node's own estimate from the retention root, not a census of stored bodies.

Transactions were requested for both blocks. Hashes are not copied. The byte counts are protobuf message lengths.

The pruning-point call took 24.572 ms and returned 504,847 bytes. The response did not carry the header-only mark. It contained 861 transaction messages, 860 inputs, and 864 outputs, and the verbose data listed 861 transaction ids. It was a chain block, header version 3. Its DAA score was 2,181,794, its blue score was 2,160,002, and its timestamp was 1,798,416,817,694. Those three anchor figures match the 16:31 reading and the 17:11 reading. It had 41 parent levels, 78 parent hashes, one direct child, 4 merge-set blues, and 0 merge-set reds. That child was not fetched.

The other block is the verbose-data selected parent, not a walk of the parent list. The call took 2.560 ms and returned 3,600 bytes. The header-only mark was set. The response contained 0 transaction messages, and the verbose data listed 0 transaction ids. It was a chain block, header version 3. Relative to the pruning point: DAA minus 4, blue score minus 4, timestamp minus 586 ms. It had 41 parent levels, 41 parent hashes, 3 children, 1 merge-set blue, and 0 merge-set reds. Those children were not fetched.

On the 17:11 calls an empty transaction group was the request. It was not evidence that the body was missing. This call asked for the bodies. The pruning point returned one transaction message for each verbose id. The selected parent is marked header-only and returned none. This one parent does not say whether every other block below the pruning point is marked the same way.

Virtual DAA is 12,844 above the 17:11 virtual DAA. The block-count estimate is higher by the same 12,844. The estimate is 1,449,830, which is virtual DAA minus the same pruning-point DAA. Not a rate.

The info call after the block reads took 1.823 ms. Free space at 17:33:03 was 39.07 GB. The process working set was 3,643.1 MB. Not a rate.

The fan 512 projection remains 511 siblings left. This pass did not start a closed node.

**A** for the clocks and the counts. **C** for nothing else on this page.
