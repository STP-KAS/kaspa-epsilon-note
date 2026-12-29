# Pruning-point child transaction body, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies. tKAS has no value.

Read-only. The same public TN14 node, still `kaspad 2.3.0-tn14.1`, still synced, still the process that had been up since the morning of 28 Dec. It was not restarted. No transaction was submitted. This pass is not a closed chain and not an advisory.

This is not a `follow`, not an `audit`, not the morning ladder, not the six twofold windows, not the 16:10 selected-path header sample, not the 16:31 retention reading, not the 17:11 pruning-point child flags, not the 17:33 pruning-point parent body, and not the 17:51 selected-parent side bodies. It does not call `getVirtualChainFromBlock`. The sink was not read. The selected parent was not read. The two side children were not read. The ranked path was not used. A larger shared-output fan was not broadcast. The worker was not topped up.

Desk clock, Europe/Brussels, the block reads finished at 18:09:53. The node was synced on every call. Mempool was 0 before the block reads and 0 after. Tips were 2. Virtual parents were 1.

The server call took 4.616 ms. The info call took 1.494 ms. The dag call took 1.270 ms. Block count and header count were both 1,472,210. Virtual DAA score was 3,654,004. Past median time was 1,798,564,053,571. Those two counts are the node's own estimate from the retention root, not a census of stored bodies.

The pruning point was a locator. Transactions were not requested for it. The call took 4.072 ms. The response had an empty transaction group because of that request. The header-only mark was absent. Its DAA score was 2,181,794, its blue score was 2,160,002, and its timestamp was 1,798,416,817,694. Those three anchor figures match the 16:31 reading. It still had one direct child. Hashes are not copied. The byte count below is a JSON message length, not a protobuf length.

That child was the whole direct-child set. Transactions were requested. The call took 21.333 ms and returned 853,276 bytes. The header-only mark was absent. It contained 854 transaction messages, 853 inputs, and 854 outputs, and the verbose data listed 854 transaction ids. The 17:11 flags call listed 854 ids and did not request the messages. This call returned one message for each of those ids. It was a chain block, header version 3. Relative to the pruning point: DAA plus 1, blue score plus 1, timestamp plus 130 ms. It had 41 parent levels, 44 parent hashes, 2 children, 1 merge-set blue, and 0 merge-set reds. The 17:11 flags call reported 44 parents across levels and did not split levels from hashes. Those two children were not fetched.

An empty transaction group on the locator is the request. It is not evidence that the pruning-point body is missing. This one child does not say whether every later block in the retained window still has a body.

Virtual DAA is 10,719 above the 17:51 virtual DAA. The block-count estimate is higher by the same 10,719. The estimate is 1,472,210, which is virtual DAA minus the same pruning-point DAA. Not a rate.

The info call after the block reads took 0.444 ms. Free space at 18:09:54 was 38.13 GB. The process working set was 4,066.7 MB. Not a rate.

The fan 512 projection remains 511 siblings left. This pass did not start a closed node.

**A** for the clocks and the counts. **C** for nothing else on this page.
