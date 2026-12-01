# DOD-10c technical reconciliation, 2026-12-01

Status: bounded independent source/evidence consistency review, not a full offline replay or final publication acceptance. The frozen CASE-STUDY.md at blob 50a110cf2fba933702e78279f17034ec0f7333af (archive base 1a193fc508d11dd9e4ec0d48805a3d84634cecc4) is preserved verbatim. This dated supplement supersedes its current-status statements only; historical receipts are not rewritten.

## Verified checks

| Check | Result |
| --- | --- |
| Archived case-study identity | Matches reported 6f273d60 CASE-STUDY.md blob exactly |
| v4 model controls | Archived dod8/batch-model-v4.json contains 25 controls, each ok=true: eight inherited, fifteen temporal/refusal and two integration checks. Section 4's “23” and “13 synthetic temporal” are inconsistent; section 13's 25 is correct. Receipt inspection, not a fresh model execution. |
| BEFORE allocation split | 1,167,060 / 5,266,241 = 22.161158%; correct |
| Scope-only median difference | 1 - 1,441.642 / 1,776.35 = 18.842458%; correct |
| Frozen allocation correction | 527.671 / 88,298.354 = 0.597600%; correct |
| #624 lifecycle sum | 45,615 + 138,915 + 130,637 + 30,874 = 346,041 seconds; correct |
| AFTER initial exact-head total | 131431 + 105012 + 107730 + 108538 + 106829 + 695 = 560235 seconds; correct, heterogeneous provisional inventory only |

The BEFORE outcome labels “32 first-attempt green; 6 retried; 14 ended not-success” are not mutually exclusive categories; do not present them as a partition. A full row-level reconciliation of their overlap and independent replay remains owed. No new comparative saving or invoice is inferred.

## Delivery changes since the frozen November 29 document

- B1/B4 and relock work landed in #650: qualified PR head 02fbb991, merged ef26cc2a, identical tree e8866a2c. CI 46550301317 and repro 46550301178 succeeded; #644 and #629 merged, #648 incorporated. The postmerge Intel obligation remains failed: run 46573314471 allocated 38,065 seconds across nine runner-assigned jobs (excluding skipped placeholders). Lower cancelled after 14,520s including teardown; moves passed 426 tests then artifact upload ENOTFOUND; join and qualification refused. Repro 46573314386 succeeded. #657 is the recovery candidate. Do not claim full native acceptance or a hosted B4 speedup.
- v0.4 docs routing: #647/#649/#646 delivered. #646 PR CI 46352527714 DOCS_ROUTE and push CI 46353317538 DOCS_TREE_REUSE; qualification job 141631045968 binds baseline 22dcf845, not 9373fce2. 835 aggregate runner seconds includes successful PR/push CI and repro. Not a matched counterfactual. v0.5 implementation delivered; #656 awaits valid Intel baseline and real docs-route demonstration.
- AFTER observation: six provisionally eligible of 50 (#617,#634,#605,#647,#649,#646), #645 held for donor attribution, #541 and #650 forward deliveries excluded under proposed policy; #644/#629 same-merge donors are held/excluded from independent lifecycle counting. No membership policy ratification or complete acquisition/replay claimed. 18 exact-head runs collected initially; 12 successful, six skipped. See #637 comment 7285616064. Natural monitoring belongs in CI-08; no manufacturing samples.
- DOD-10d: anonymized upstream handoff delivery recorded in #603 comment 7252218320 (f8495507). Upstream adoption is separate.
- #628 remains open as implementation, not abandoned: integration candidate 82fdc8df on prep/628-on-657-b2d905d6; POSIX, current-line and real recovery qualification pending.
- #637's actual body now carries transferred CI-03a, CI-07a–f, CI-08a, CI-11–16 and CI-19–25 rows. Monitoring transfer does not authorize closing unresolved implementation PRs.

## Closure gates

Keep #603 open until the finite case-study review/acceptance and implementation disposition are recorded. The 50-PR natural cohort may be transferred to #637 as ongoing observation with explicit scope acceptance, without claiming a measured win. Keep the public-facing case study held until its review and anonymization are accepted. Preserve the historical frozen charts, raw receipts, model assumptions, and no-adoption decisions.

Sources: #603 comments 7317715572, 7315783494, 7288415411; #637 comments 7317714921, 7285616064; #657 comment 7317773502; #628 comment 7318358531. No hosted run initiated and no production source changed in this review.
