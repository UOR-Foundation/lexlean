# ADR-0005: Proof blocks, import scope and reusable certificates

Status: Proposed reconciliation of overlapping historical designs, not a new
accepted proof policy. See [ADR-0004](ADR-0004-proof-import-boundary.md).

## Recover the decision boundary

[#342](https://github.com/UOR-Foundation/lexlean/issues/342) generalizes
Mathlib imports and distinguishes replayed, certificate-checked and imported
claims. [#343](https://github.com/UOR-Foundation/lexlean/issues/343) explicitly
states that its phases 3–6 overlap #342 and asks whether it should supersede
that tracker. It also requires owner acceptance before a prototype becomes
a PR. No direct approval of that supersession was found in the visible
comments. Record one governing design only after owner disposition; keep
#333–341's distinct acceptance boundaries and #344–360's block-specific
work until the selected plan preserves every outstanding requirement.

The block proposal uses a dual-digest PrismPM DigestSet and pinned kernel
replay, binding and axiom checks. The effective LexLean identity contract
is BLAKE3 κ labels ([ADR-0002](ADR-0002-content-identity.md)); dual digest
requirements must be justified by an actual external format, not a
second internal identity algorithm. #438's certified streaming SHA-256
proposal was explicitly scoped to future replay-cache work; the current
BLAKE3 contract requires reevaluating that prerequisite, not silently
deleting it. #440 is partially addressed by the certified BLAKE3 library;
SHA-512 and Ed25519 verification remain distinct acceptance scope.

## Certificate and replay boundaries

#353 proposes certificate naming by root closure and compiler identity
rather than whole-project semantic ID. #558 and #568 discuss process-store
and certificate naming together; #568 explicitly excludes the latter
change and reports an earlier code/spec mismatch. #559 is merged, but
that merge receipt does not establish that #353's cross-project binding,
unchanged-root reuse or planted negative acceptance all hold. The current v0.5 source and §17.17 agree on semantic-ID naming; the earlier
mismatch is historical at the inspected revision. This does not establish
root-content naming or cross-project reuse. See the [verification campaign
reconciliation](../architecture/decision-reconciliation.md#verification-campaign-disposition)
for exact source and remaining obligations. #354's statement/declaration IDs are also not a substitute
for replay and binding.

The current process store on v0.5 is an operational optimization, selected
by LEXLEAN_VERIFY_STORE. It preserves the published verification bytes per
§22.13; it does not authorize independent imported proof claims.
Reconcile #391 and #481's kernel replay work within the existing verification
boundary; no reduced kernel obligation is implied.

## Decision requested

Confirm whether #343 becomes the canonical proof-block campaign with #342's
unique obligations retained by reference; establish digest/interoperability
boundary, certificate naming authority, and a single measurement/acceptance
plan. No issue is closed by this recovery record.
