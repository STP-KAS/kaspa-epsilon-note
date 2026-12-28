# Kaspa Epsilon, foundations, 28 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** tKAS has no value. The [disclaimer](DISCLAIMER.md) applies to every page.

Intentions are good. The thought process is questionable.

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
