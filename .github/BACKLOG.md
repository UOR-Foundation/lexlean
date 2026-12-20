# LexLean stabilization

Please finish an existing defect, restore qualification or consolidate outstanding
work before starting a feature. Keep evidence and source branches until delivery
is verified. These rules apply to maintainers too.

The frozen cohort at 2026-12-20 19:42:50 UTC has 116 issues and 51 PRs.
Each ID retires permanently on closure. Reopening cannot replenish the cohort.
New issues and unadmitted new PRs close automatically. Existing PRs remain open
for revision. Work on an existing branch where possible. For a replacement PR,
arrange review on the original thread first. The maintainer can admit the closed
submission and reopen it. Approved delivery PRs and explicit emergencies are
tracked outside the frozen cohort, so the raw GitHub count can differ.

Give the target ID, existing acceptance criteria, implementation and test evidence.
An independent maintainer or administrator checks the diff for unrelated scope
and posts one plain comment with full current commit IDs and a substantive reason.

    /backlog-admit #719 HEAD_SHA BASE_SHA acceptance criteria and evidence reviewed

For urgent regressions use the following on the PR, or omit both SHAs on the issue.

    /backlog-exception critical HEAD_SHA BASE_SHA impact and rationale for immediate work

Post /backlog-revoke to withdraw authorization. Post a fresh command after a
base or head change. Edited commands are invalid. Never use an exception to
skip CI or architecture review. A shared head needs a distinct commit per PR.

Require the backlog/freeze commit status on main and release branches. The
default branch workflow reads metadata only and reconciles every three hours.
Use manual dispatch for immediate reconciliation after installation. Errors
require investigation in Actions. This status supplements all existing gates.
