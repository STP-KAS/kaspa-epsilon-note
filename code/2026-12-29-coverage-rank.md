# Coverage rank for a full byte budget, 29 December 2026

> **Experimental. Not advice. Not a pin. Not a rate.** The [disclaimer](../DISCLAIMER.md) applies. This is a local change on the desk copy of the prototype. It is not an upstream commit, not an issue, and not a disclosure.

The stock `offer` path keeps the first live script that fits. Its own comment says it implements no ranking. That is visible. On the afternoon rounds, a 1,024-byte budget stored 12 scripts. Those 12 were successors, each covering one output. The shared script, which covered every remaining sibling, came back `Full`.

`offer_ranked` uses the same checks. A script that does not match a live lock is still unanchored. A script larger than the whole budget is still `Full`. A script that is already stored is still `Known`. Grace records are still spent before any live opening. The difference is only when the remainder cannot hold the candidate and a stored opening covers strictly fewer live rows. That narrower opening is dropped, and the wider one is stored. An opening with the same row count, or a wider one, stays. `offer` is unchanged.

The rule, in one line: spend the scarce bytes on the opening that covers more live rows.

## Offline check

Three tests in `code/rank_admission.rs`, run against the local library. All three passed. The rest of the library tests still passed: the previous 27, plus these 3, 30 in total, 0 failed.

1. Twelve unique 20-byte scripts fill 1,008 of 1,024 bytes. A 14-byte script shared by 64 rows is `Full` on `offer` and `Stored` on `offer_ranked`. One unique opening is dropped. The shared script is known on all 64 rows. Charge becomes 11 × 84 + 78.
2. A thirteenth unique script, with one row, does not evict any of the twelve. `offer_ranked` returns `Full`.
3. A budget that holds one 14-byte script replaces a 4-row opening with a 40-row opening.

**A** for those three results. **B** for the 64-byte record charge, which is the existing library constant. **C** for nothing in the tests.

The patch against the local tree is [2026-12-29-offer-ranked.patch](2026-12-29-offer-ranked.patch). It is not applied on the public binary `csi-tn14`. That binary still has no budget flag. The ranked path is a library method the desk harness calls beside `offer`.
