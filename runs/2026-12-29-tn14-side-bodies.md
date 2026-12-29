# Selected-parent side bodies, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies. tKAS has no value.

Read-only. The same public TN14 node, still `kaspad 2.3.0-tn14.1`, still synced, still the process that had been up since the morning of 28 Dec. It was not restarted. No transaction was submitted. This pass is not a closed chain and not an advisory.

This is not a `follow`, not an `audit`, not the morning ladder, not the six twofold windows, not the 16:10 selected-path header sample, not the 16:31 retention reading, not the 17:11 pruning-point child, and not the 17:33 pruning-point parent body. It does not call `getVirtualChainFromBlock`. The sink was not read. The pruning point's direct child was not read. The ranked path was not used. A larger shared-output fan was not broadcast. The worker was not topped up.

Desk clock, Europe/Brussels, the block reads finished at 17:51:39. The node was synced on every call. Mempool was 0 before the block reads and 0 after. Tips were 3. Virtual parents were 2.

The server call took 1.693 ms. The info call took 0.461 ms. The dag call took 0.335 ms. Block count and header count were both 1,461,491. Virtual DAA score was 3,643,285. Past median time was 1,798,562,951,886. Those two counts are the node's own estimate from the retention root, not a census of stored bodies.

The pruning point and its selected parent were read only as locators. Transactions were not requested for either of them. The pruning-point locator took 3.025 ms. The selected-parent locator took 0.553 ms. The pruning-point DAA is still 2,181,794, its blue score is still 2,160,002, and its timestamp is still 1,798,416,817,694. The selected parent is still marked header-only, still 4 DAA scores and 4 blue scores below, and its timestamp is still 586 ms earlier. It still has 3 children. One of those children is the pruning point. That child was not fetched. The byte counts below are JSON message lengths, not protobuf lengths, so they are not the same unit as the 17:33 figures.

The other two children were requested with transactions. Hashes are not copied. Neither of them is the pruning point's direct child.

The first of those children is not a chain block. It has the same DAA score, the same blue score, and the same timestamp as the pruning point. The call took 13.294 ms and returned 879,659 bytes. The header-only mark was absent. It contained 861 transaction messages, 860 inputs, and 864 outputs, and the verbose data listed 861 transaction ids. Those three counts match the pruning-point body logged at 17:33. This pass did not request that body again and did not compare the ids. It was header version 3. It had 41 parent levels, 78 parent hashes, 2 children, 4 merge-set blues, and 0 merge-set reds.

The second child is not a chain block. The call took 2.323 ms and returned 6,431 bytes. The header-only mark was absent. It contained 1 transaction message, 0 inputs, and 2 outputs, and the verbose data listed 1 transaction id. Relative to the pruning point: DAA minus 2, blue score minus 2, timestamp minus 512 ms. It was header version 3. It had 41 parent levels, 57 parent hashes, 2 children, 2 merge-set blues, and 0 merge-set reds.

The header-only selected parent is one block. It does not describe these two children. The block 2 DAA scores below the pruning point still returned a transaction message. These two children do not say whether every other block below the pruning point is marked header-only.

Virtual DAA is 11,661 above the 17:33 virtual DAA. The block-count estimate is higher by the same 11,661. The estimate is 1,461,491, which is virtual DAA minus the same pruning-point DAA. Not a rate.

The info call after the block reads took 0.293 ms. Free space at 17:51:39 was 38.87 GB. The process working set was 3,850.4 MB. Not a rate.

The fan 512 projection remains 511 siblings left. This pass did not start a closed node.

**A** for the clocks and the counts. **C** for nothing else on this page.
