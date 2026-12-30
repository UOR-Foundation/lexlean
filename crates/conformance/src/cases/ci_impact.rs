//! The documentation route of the gate (SPEC.md §9.4, RP-14, #598): the
//! change classifier `.github/ci-impact.sh`, the plan's routes, the final
//! qualification `.github/scripts/qualify-run.sh`, and the route of the
//! reproducibility job, each run against planted trees, runs and results, so
//! that each decision is shown and each way of being wrong is refused.
//!
//! The stand-in for `gh` serves JSON fixtures by repository path and applies
//! the real `--jq` filter of each call, so the event, repository and job
//! filters of the scripts are exercised rather than assumed.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{json, Value};

use crate::support;

/// The supported-host contexts of §8.3, as the plan reads them.
const HOSTS: [&str; 4] = [
    "build and non-Lean tests (aarch64-unknown-linux-gnu)",
    "build and non-Lean tests (x86_64-apple-darwin)",
    "build and non-Lean tests (aarch64-apple-darwin)",
    "build and non-Lean tests (x86_64-pc-windows-msvc)",
];
const INTEL_HOST: &str = "build and non-Lean tests (x86_64-apple-darwin)";
const INTEL_CONSTRUCTION: &str = "Intel test construction and local targets";
const INTEL_LANE: &str = "Intel conformance (moves)";

/// A planted qualification: what it is, the needs context, the plan's
/// outputs, and the words the refusal must contain.
type QualificationPlant<'a> = (
    &'a str,
    &'a str,
    Value,
    Vec<(&'a str, &'a str)>,
    Vec<(&'a str, &'a str)>,
    String,
);

/// A qualification that must pass: its receipt, commit, passed jobs, the
/// plan's outputs, and the event.
type ValidQualification<'a> = (
    &'a str,
    &'a str,
    Vec<&'a str>,
    Vec<(&'a str, &'a str)>,
    Vec<(&'a str, &'a str)>,
);

struct Scratch {
    _temp: tempfile::TempDir,
    dir: PathBuf,
    stub: PathBuf,
    path: String,
}

impl Scratch {
    fn new() -> Self {
        let temp = tempfile::tempdir().expect("tempdir");
        let dir = temp.path().join("repo");
        let stub = temp.path().join("stub");
        std::fs::create_dir_all(&dir).expect("repo");
        for sub in ["runs/ci.yml", "runs/reproducibility.yml", "jobs", "run"] {
            std::fs::create_dir_all(stub.join(sub)).expect("stub");
        }
        let bin = temp.path().join("bin");
        std::fs::create_dir(&bin).expect("bin");
        let gh = bin.join("gh");
        std::fs::write(
            &gh,
            "#!/usr/bin/env bash\n\
             [ -z \"${STUB_FAIL:-}\" ] || exit 1\n\
             [ \"$1\" = api ] || exit 2\n\
             shift\n\
             path=''\n\
             filter='.'\n\
             while [ \"$#\" -gt 0 ]; do\n\
               case \"$1\" in\n\
                 --jq) filter=$2; shift 2 ;;\n\
                 --paginate) shift ;;\n\
                 -X | -f) shift 2 ;;\n\
                 *) path=$1; shift ;;\n\
               esac\n\
             done\n\
             case \"$path\" in\n\
               */actions/workflows/*/runs\\?*)\n\
                 workflow=${path#*/actions/workflows/}; workflow=${workflow%%/*}\n\
                 sha=${path#*head_sha=}; sha=${sha%%&*}\n\
                 file=\"$STUB_DIR/runs/$workflow/$sha.json\"\n\
                 [ -f \"$file\" ] || file=\"$STUB_DIR/no-runs.json\" ;;\n\
               */actions/runs/*/jobs\\?*)\n\
                 id=${path#*/actions/runs/}; id=${id%%/*}\n\
                 file=\"$STUB_DIR/jobs/$id.json\"\n\
                 [ -f \"$file\" ] || exit 1 ;;\n\
               */actions/runs/*)\n\
                 id=${path#*/actions/runs/}; id=${id%%/*}\n\
                 file=\"$STUB_DIR/run/$id.json\"\n\
                 [ -f \"$file\" ] || exit 1 ;;\n\
               */pulls\\?*) file=\"$STUB_DIR/pulls.json\" ;;\n\
               *) exit 2 ;;\n\
             esac\n\
             jq -r \"$filter\" < \"$file\"\n",
        )
        .expect("gh");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&gh, std::fs::Permissions::from_mode(0o755)).expect("chmod");
        }
        std::fs::write(stub.join("no-runs.json"), r#"{"workflow_runs":[]}"#).expect("runs");
        std::fs::write(stub.join("pulls.json"), "[]").expect("pulls");
        let path = format!("{}:{}", bin.display(), std::env::var("PATH").expect("PATH"));
        let scratch = Self {
            _temp: temp,
            dir,
            stub,
            path,
        };
        scratch.git(&["init", "-q", "-b", "release/v0.4"]);
        scratch
    }

    fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .current_dir(&self.dir)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)
            .expect("utf8")
            .trim()
            .to_owned()
    }

    fn write(&self, name: &str, text: &str) {
        let path = self.dir.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
        std::fs::write(path, text).expect("write");
    }

    /// Commit everything as it stands, from `parent` checked out detached.
    fn commit_on(&self, parent: &str, change: impl FnOnce(&Self)) -> String {
        self.git(&["checkout", "-q", "--detach", parent]);
        change(self);
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", "change"]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// A merge commit with first parent `first` and second parent `second`.
    fn merge(&self, first: &str, second: &str) -> String {
        self.git(&["checkout", "-q", "--detach", first]);
        self.git(&["merge", "-q", "--no-ff", "-m", "merge", second]);
        self.git(&["rev-parse", "HEAD"])
    }

    /// The runs `gh` lists for `workflow` on `sha`: (id, event, repository),
    /// each a completed and successful run on `sha`, as the provider names
    /// them; the reads keep only those, on the exact commit (#620).
    fn runs(&self, workflow: &str, sha: &str, runs: &[(u64, &str, &str)]) {
        let runs: Vec<Value> = runs
            .iter()
            .map(|(id, event, repository)| {
                json!({
                    "id": id,
                    "event": event,
                    "status": "completed",
                    "conclusion": "success",
                    "head_sha": sha,
                    "head_repository": {"full_name": repository},
                })
            })
            .collect();
        std::fs::write(
            self.stub.join(format!("runs/{workflow}/{sha}.json")),
            json!({ "workflow_runs": runs }).to_string(),
        )
        .expect("runs");
    }

    /// What `gh` reads of run `id` itself: its head, repository, event and
    /// conclusion, as a run of `ci.yml`.
    fn run_meta(&self, id: u64, sha: &str, event: &str, repository: &str) {
        std::fs::write(
            self.stub.join(format!("run/{id}.json")),
            json!({
                "id": id,
                "head_sha": sha,
                "event": event,
                "conclusion": "success",
                "path": ".github/workflows/ci.yml",
                "head_repository": {"full_name": repository},
            })
            .to_string(),
        )
        .expect("run");
    }

    fn jobs(&self, id: u64, jobs: &[(String, String)], steps: &[(&str, &str)]) {
        let steps: Vec<Value> = steps
            .iter()
            .map(|(name, conclusion)| json!({"name": name, "conclusion": conclusion}))
            .collect();
        let jobs: Vec<Value> = jobs
            .iter()
            .map(|(name, conclusion)| json!({"name": name, "conclusion": conclusion, "steps": steps}))
            .collect();
        std::fs::write(
            self.stub.join(format!("jobs/{id}.json")),
            json!({ "jobs": jobs }).to_string(),
        )
        .expect("jobs");
    }

    fn clear_stub(&self) {
        for sub in ["runs/ci.yml", "runs/reproducibility.yml", "jobs"] {
            for entry in std::fs::read_dir(self.stub.join(sub))
                .expect("stub")
                .flatten()
            {
                std::fs::remove_file(entry.path()).expect("clear");
            }
        }
        std::fs::write(self.stub.join("pulls.json"), "[]").expect("pulls");
    }

    /// Run `script` with `args` at `commit`, checked out detached, with the
    /// environment `env`; its outputs, by name.
    fn run(
        &self,
        script: &Path,
        args: &[&str],
        commit: &str,
        env: &[(&str, &str)],
    ) -> (bool, std::collections::BTreeMap<String, String>, String) {
        self.git(&["checkout", "-q", "--detach", commit]);
        let out = self.dir.join("../out");
        let summary = self.dir.join("../summary");
        let _ = std::fs::remove_file(&out);
        let _ = std::fs::remove_file(&summary);
        let root = support::repo_root();
        let mut command = Command::new("bash");
        command
            .current_dir(&self.dir)
            .arg(script)
            .args(args)
            .env("PATH", &self.path)
            .env("STUB_DIR", &self.stub)
            .env("REPO", "owner/repo")
            .env("GITHUB_OUTPUT", &out)
            .env("GITHUB_STEP_SUMMARY", &summary)
            .env(
                "LEXLEAN_CI_ROWS",
                root.join(".github/vv-rows.json").as_std_path(),
            )
            .env(
                "LEXLEAN_CI_BDD_PARTS",
                root.join(".github/bdd-parts.json").as_std_path(),
            );
        for (name, value) in env {
            command.env(name, value);
        }
        let output = command.output().expect("the script runs");
        let text = std::fs::read_to_string(&out).unwrap_or_default();
        let values = text
            .lines()
            .filter_map(|line| line.split_once('='))
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect();
        let summary = std::fs::read_to_string(&summary).unwrap_or_default();
        (
            output.status.success(),
            values,
            format!("{summary}{}", String::from_utf8_lossy(&output.stderr)),
        )
    }
}

fn named(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(name, conclusion)| ((*name).to_owned(), (*conclusion).to_owned()))
        .collect()
}

/// The jobs of a run of the gate, every leg among them: `whole` (every job
/// passed), `linux` (every job passed but the Intel jobs, skipped), `intel`
/// (honesty and the Intel jobs passed, the rest skipped) and `docs` (honesty
/// and the documentation route passed, the rest skipped).
fn gate_jobs(kind: &str, legs: &[String]) -> Vec<(String, String)> {
    let mut jobs: Vec<(String, String)> = Vec::new();
    let mut put =
        |name: &str, conclusion: &str| jobs.push((name.to_owned(), conclusion.to_owned()));
    let pass = "success";
    let skip = "skipped";
    put("plan", pass);
    put("qualification", pass);
    put("honesty", pass);
    for leg in legs.iter().filter(|leg| leg.as_str() != "honesty") {
        let name = format!("just vv ({leg})");
        put(
            &name,
            if matches!(kind, "whole" | "linux") {
                pass
            } else {
                skip
            },
        );
    }
    for name in ["bootstrap export", "atlas (prefix)", "atlas (join)"] {
        put(
            name,
            if matches!(kind, "whole" | "linux") {
                pass
            } else {
                skip
            },
        );
    }
    for host in HOSTS.iter().filter(|host| **host != INTEL_HOST) {
        put(
            host,
            if matches!(kind, "whole" | "linux") {
                pass
            } else {
                skip
            },
        );
    }
    let intel = match kind {
        "whole" | "intel" => pass,
        _ => skip,
    };
    for name in [INTEL_CONSTRUCTION, INTEL_LANE, INTEL_HOST] {
        put(name, intel);
    }
    put(
        "documentation",
        if matches!(kind, "whole" | "linux" | "docs") {
            pass
        } else {
            skip
        },
    );
    jobs
}

/// RP-14: the documentation route, run against planted trees and runs.
pub(crate) fn impact_decisions() {
    // Bash, `git`, `jq` and the stand-in on a `:`-separated `PATH`, where the
    // plan runs (§9.4): no decision depends on the host, as for the plan.
    if !cfg!(target_os = "linux") {
        return;
    }
    let root = support::repo_root();
    let classifier = root.join(".github/ci-impact.sh");
    let plan = root.join(".github/ci-plan.sh");
    let qualify = root.join(".github/scripts/qualify-run.sh");
    let classifier_text =
        std::fs::read_to_string(classifier.as_std_path()).expect("the classifier");
    let rows: Vec<Value> = serde_json::from_str(
        &std::fs::read_to_string(root.join(".github/vv-rows.json").as_std_path())
            .expect("the legs"),
    )
    .expect("the legs are JSON");
    let legs: Vec<String> = rows
        .iter()
        .map(|row| row["part"].as_str().expect("a part").to_owned())
        .collect();

    let s = Scratch::new();
    s.write("README.md", "# Sample\n\nThe first text.\n");
    s.write("CHANGELOG.md", "# Changes\n");
    s.write("src/lib.rs", "pub fn f() {}\n");
    s.write("tool.sh", "#!/bin/sh\necho tool\n");
    s.write(".github/ci-impact.sh", &classifier_text);
    // The inventory the classifier reads as the baseline commits it: the
    // documentation classes, and beside them paths of the full gate's.
    s.write(
        ".github/documentation-inventory.tsv",
        "# the planted inventory\n\
         readme\tREADME.md\tRP-11, RP-12\n\
         guide\tdocs/guide.md\taudit-documentation\n\
         guide\tdocs/sub/deep.md\taudit-documentation\n\
         logo\tassets/lexlean-logo.png\taudit-documentation\n\
         logo\tassets/lexlean-logo.svg\taudit-documentation\n\
         release\tCHANGELOG.md\tthe cut\n\
         contract\tAGENTS.md\tthe rule table\n\
         fixture\tbootstrap/README.md\tbootstrap cases\n",
    );
    // Paths that end like, or begin like, the documentation path.
    s.write("bootstrap/README.md", "# Bootstrap\n");
    s.write("src/README.md", "# Source\n");
    s.write("README.md.bak", "# Old\n");
    // The other documentation classes, and paths beside them that are not.
    s.write("AGENTS.md", "# Agents\n");
    s.write("docs/guide.md", "# Guide\n");
    s.write("docs/sub/deep.md", "# Deep\n");
    s.write("docs/notes.txt", "notes\n");
    s.write("docs.md", "# Not under docs\n");
    s.write("mydocs/x.md", "# Another tree\n");
    s.write("assets/lexlean-logo.svg", "<svg/>\n");
    s.write("assets/other.png", "other\n");
    std::fs::create_dir_all(s.dir.join("assets")).expect("assets");
    std::fs::write(
        s.dir.join("assets/lexlean-logo.png"),
        [0x89, b'P', b'N', b'G', 0, 1],
    )
    .expect("png");
    // The executable is executable on disk too: every later commit adds the
    // working tree whole, and would read its mode from the file.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(
            s.dir.join("tool.sh"),
            std::fs::Permissions::from_mode(0o755),
        )
        .expect("chmod");
    }
    s.git(&["add", "-A"]);
    s.git(&["update-index", "--chmod=+x", "tool.sh"]);
    s.git(&["commit", "-q", "-m", "base"]);
    let base = s.git(&["rev-parse", "HEAD"]);

    // 1. The classifier, on exact trees.
    let classify = |baseline: &str, candidate: &str| -> String {
        let output = Command::new("bash")
            .current_dir(&s.dir)
            .arg(classifier.as_std_path())
            .args(["classify", baseline, candidate])
            .output()
            .expect("the classifier runs");
        assert!(output.status.success(), "the classifier decides, always");
        String::from_utf8(output.stdout).expect("utf8")
    };
    let readme = s.commit_on(&base, |s| {
        s.write("README.md", "# Sample\n\nThe second text.\n")
    });
    assert_eq!(
        classify(&base, &readme),
        "docs\n",
        "§9.4: a README edit is documentation"
    );
    // Each audited class, alone and together, is documentation.
    for (what, change) in [
        (
            "a Markdown file under docs",
            Box::new(|s: &Scratch| s.write("docs/guide.md", "# Guide\n\nMore.\n"))
                as Box<dyn Fn(&Scratch)>,
        ),
        (
            "a Markdown file deep under docs",
            Box::new(|s: &Scratch| s.write("docs/sub/deep.md", "# Deep\n\nMore.\n")),
        ),
        (
            "the PNG logo, in place",
            Box::new(|s: &Scratch| {
                std::fs::write(
                    s.dir.join("assets/lexlean-logo.png"),
                    [0x89, b'P', b'N', b'G', 0, 2],
                )
                .expect("png")
            }),
        ),
        (
            "the SVG logo, in place",
            Box::new(|s: &Scratch| s.write("assets/lexlean-logo.svg", "<svg>2</svg>\n")),
        ),
        (
            "every class at once",
            Box::new(|s: &Scratch| {
                s.write("README.md", "# Sample\n\nAll.\n");
                s.write("docs/guide.md", "# Guide\n\nAll.\n");
                s.write("assets/lexlean-logo.svg", "<svg>all</svg>\n");
            }),
        ),
    ] {
        let candidate = s.commit_on(&base, |s| change(s));
        assert_eq!(
            classify(&base, &candidate),
            "docs\n",
            "§9.4: {what} is documentation"
        );
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let executable = s.commit_on(&base, |s| {
            s.write("docs/guide.md", "#!/bin/sh\n");
            std::fs::set_permissions(
                s.dir.join("docs/guide.md"),
                std::fs::Permissions::from_mode(0o755),
            )
            .expect("chmod");
        });
        assert!(
            classify(&base, &executable)
                .contains("docs/guide.md is not a regular file of mode 100644"),
            "§9.4: an executable under docs is the gate"
        );
        let linked = s.commit_on(&base, |s| {
            std::fs::remove_file(s.dir.join("docs/guide.md")).expect("rm");
            std::os::unix::fs::symlink("../src/lib.rs", s.dir.join("docs/guide.md")).expect("ln");
        });
        assert!(
            classify(&base, &linked).starts_with("full\t"),
            "§9.4: a link under docs is the gate"
        );
    }
    let plants: Vec<(&str, String, &str)> = vec![
        (
            "documentation and code together",
            s.commit_on(&base, |s| {
                s.write("README.md", "# Sample\n\nOther.\n");
                s.write("src/lib.rs", "pub fn g() {}\n");
            }),
            "src/lib.rs is not a documentation path",
        ),
        (
            "a README made executable",
            s.commit_on(&base, |s| {
                s.write("README.md", "# Sample\n\nOther.\n");
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    std::fs::set_permissions(
                        s.dir.join("README.md"),
                        std::fs::Permissions::from_mode(0o755),
                    )
                    .expect("chmod");
                }
            }),
            "not a regular file of mode 100644",
        ),
        (
            "a deleted README",
            s.commit_on(&base, |s| {
                std::fs::remove_file(s.dir.join("README.md")).expect("rm");
            }),
            "is not modified in place (status D)",
        ),
        (
            "an executable renamed to a documentation name",
            s.commit_on(&base, |s| {
                s.git(&["mv", "-f", "tool.sh", "README.md"]);
            }),
            "README.md is not a regular file of mode 100644",
        ),
        (
            "an executable renamed under docs",
            s.commit_on(&base, |s| {
                s.git(&["mv", "tool.sh", "docs/tool.md"]);
            }),
            "not modified in place",
        ),
        (
            "an added file whose name holds a newline",
            s.commit_on(&base, |s| s.write("README.md\nsrc", "x\n")),
            "is not modified in place (status A)",
        ),
        (
            "a path that only looks like the README",
            s.commit_on(&base, |s| {
                s.write("README.md ", "x\n");
                s.write("README.md", "# Sample\n\nOther.\n");
            }),
            "not modified in place (status A)",
        ),
        (
            "another Markdown file",
            s.commit_on(&base, |s| s.write("CHANGELOG.md", "# Changes\n\n- one\n")),
            "CHANGELOG.md is not a documentation path",
        ),
        (
            "an identical tree",
            s.commit_on(&base, |_| {}),
            "the trees are identical",
        ),
        (
            "an in-place edit of another document named README.md",
            s.commit_on(&base, |s| {
                s.write("bootstrap/README.md", "# Bootstrap\n\nMore.\n")
            }),
            "bootstrap/README.md is not a documentation path",
        ),
        (
            "an in-place edit of README.md under a directory",
            s.commit_on(&base, |s| s.write("src/README.md", "# Source\n\nMore.\n")),
            "src/README.md is not a documentation path",
        ),
        (
            "a Markdown file added under docs without its inventory row",
            s.commit_on(&base, |s| s.write("docs/new.md", "# New\n")),
            "does not record the documentation paths added or deleted",
        ),
        (
            "a file under docs that is not Markdown",
            s.commit_on(&base, |s| s.write("docs/notes.txt", "notes\nmore\n")),
            "docs/notes.txt is not a documentation path",
        ),
        (
            "a Markdown file named like the tree",
            s.commit_on(&base, |s| s.write("docs.md", "# Not under docs\n\nMore.\n")),
            "docs.md is not a documentation path",
        ),
        (
            "a Markdown file of another tree",
            s.commit_on(&base, |s| {
                s.write("mydocs/x.md", "# Another tree\n\nMore.\n")
            }),
            "mydocs/x.md is not a documentation path",
        ),
        (
            "AGENTS.md, which carries pinned authority",
            s.commit_on(&base, |s| s.write("AGENTS.md", "# Agents\n\nMore.\n")),
            "AGENTS.md is not a documentation path",
        ),
        (
            "another asset",
            s.commit_on(&base, |s| s.write("assets/other.png", "changed\n")),
            "assets/other.png is not a documentation path",
        ),
        (
            "an in-place edit of a path that begins like README.md",
            s.commit_on(&base, |s| s.write("README.md.bak", "# Old\n\nMore.\n")),
            "README.md.bak is not a documentation path",
        ),
    ];
    for (what, candidate, reason) in &plants {
        let verdict = classify(&base, candidate);
        assert!(
            verdict.starts_with("full\t") && verdict.contains(reason),
            "§9.4: {what} is the full gate, for its reason: {verdict}"
        );
    }
    #[cfg(unix)]
    {
        let symlink = s.commit_on(&base, |s| {
            std::fs::remove_file(s.dir.join("README.md")).expect("rm");
            std::os::unix::fs::symlink("CHANGELOG.md", s.dir.join("README.md")).expect("ln");
        });
        let verdict = classify(&base, &symlink);
        assert!(
            verdict.starts_with("full\t"),
            "§9.4: a README made a link: {verdict}"
        );
    }
    // An executable README made a regular file again: the old mode decides
    // as well as the new one.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let executable = s.commit_on(&base, |s| {
            std::fs::set_permissions(
                s.dir.join("README.md"),
                std::fs::Permissions::from_mode(0o755),
            )
            .expect("chmod");
        });
        let restored = s.commit_on(&executable, |s| {
            s.write("README.md", "# Sample\n\nRestored.\n");
            std::fs::set_permissions(
                s.dir.join("README.md"),
                std::fs::Permissions::from_mode(0o644),
            )
            .expect("chmod");
        });
        let verdict = classify(&executable, &restored);
        assert!(
            verdict.starts_with("full\t") && verdict.contains("100755 to 100644"),
            "§9.4: a README whose mode was 100755: {verdict}"
        );
    }
    assert!(
        classify("0000000000000000000000000000000000000000", &readme).starts_with("full\t"),
        "a baseline that is no commit decides nothing"
    );
    // A Git failure after a valid README record must not hide the rest of
    // the diff. The wrapper emits only README's record and then fails.
    let partial = s.commit_on(&base, |s| {
        s.write("README.md", "# Sample\n\nChanged.\n");
        s.write("src/lib.rs", "pub fn hidden() {}\n");
    });
    let failing_git = s.stub.join("partial-git");
    std::fs::create_dir(&failing_git).expect("partial git directory");
    let git = failing_git.join("git");
    std::fs::write(
        &git,
        "#!/usr/bin/env bash\nif [ \"$1\" = diff-tree ]; then\n  command -p git \"$@\" -- README.md\n  exit 1\nfi\ncommand -p git \"$@\"\n",
    )
    .expect("partial git");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    }
    let partial_result = Command::new("bash")
        .current_dir(&s.dir)
        .arg(classifier.as_std_path())
        .args(["classify", &base, &partial])
        .env("PATH", format!("{}:{}", failing_git.display(), s.path))
        .output()
        .expect("classifier runs");
    assert!(partial_result.status.success());
    let partial_verdict = String::from_utf8(partial_result.stdout).expect("utf8");
    assert!(
        partial_verdict.starts_with("full\t") && partial_verdict.contains("could not be listed"),
        "§9.4: a partial Git listing is not evidence: {partial_verdict}"
    );
    // A listing that exits 0 but ends inside a record (README's complete
    // record, then a record cut before its path) is incomplete, not the
    // README's change alone.
    let truncating_git = s.stub.join("truncating-git");
    std::fs::create_dir(&truncating_git).expect("truncating git directory");
    let git = truncating_git.join("git");
    std::fs::write(
        &git,
        "#!/usr/bin/env bash\nif [ \"$1\" = diff-tree ]; then\n  command -p git \"$@\" -- README.md\n  printf ':100644 100644 0000000000000000000000000000000000000000 1111111111111111111111111111111111111111 M'\n  exit 0\nfi\ncommand -p git \"$@\"\n",
    )
    .expect("truncating git");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&git, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    }
    let truncated = Command::new("bash")
        .current_dir(&s.dir)
        .arg(classifier.as_std_path())
        .args(["classify", &base, &partial])
        .env("PATH", format!("{}:{}", truncating_git.display(), s.path))
        .output()
        .expect("classifier runs");
    let truncated_verdict = String::from_utf8(truncated.stdout).expect("utf8");
    assert!(
        truncated_verdict.starts_with("full\t") && truncated_verdict.contains("incomplete"),
        "§9.4: a listing cut inside a record is not evidence: {truncated_verdict}"
    );
    // A change to the classifier never decides its own route: the candidate's
    // copy, changed to admit everything, would say `docs`; the baseline's
    // says `full`, and every caller asks the baseline's (`classify-as`).
    let widened = classifier_text.replace(
        "  # The baseline's inventory decides which paths are documentation.\n",
        "  printf 'docs\\n'; return 0\n",
    );
    assert_ne!(widened, classifier_text, "the planted widening applies");
    let tampered = s.commit_on(&base, |s| {
        s.write(".github/ci-impact.sh", &widened);
        s.write("CHANGELOG.md", "# Changes\n\n- one\n");
    });
    let own = Command::new("bash")
        .current_dir(&s.dir)
        .arg(s.dir.join(".github/ci-impact.sh"))
        .args(["classify", &base, &tampered])
        .output()
        .expect("the tampered classifier runs");
    assert_eq!(
        String::from_utf8_lossy(&own.stdout),
        "docs\n",
        "the planted classifier would route itself"
    );
    let as_baseline = |baseline: &str, candidate: &str| -> String {
        let output = Command::new("bash")
            .current_dir(&s.dir)
            .arg(classifier.as_std_path())
            .args(["classify-as", baseline, candidate])
            .output()
            .expect("classify-as runs");
        String::from_utf8(output.stdout).expect("utf8")
    };
    assert!(
        as_baseline(&base, &tampered).starts_with("full\t"),
        "§9.4: the baseline's classifier refuses the change that widens it"
    );
    assert_eq!(as_baseline(&base, &readme), "docs\n");
    let bare = s.commit_on(&base, |s| {
        std::fs::remove_file(s.dir.join(".github/ci-impact.sh")).expect("rm");
    });
    let bare_readme = s.commit_on(&bare, |s| s.write("README.md", "# Sample\n\nNew.\n"));
    assert!(
        as_baseline(&bare, &bare_readme).contains("carries no classifier"),
        "§9.4: a baseline without the classifier starts no route"
    );

    // 2. The plan's routes.
    let plan_env = |event: &'static str,
                    base_ref: &'static str,
                    head_ref: &'static str,
                    reference: &'static str|
     -> Vec<(&'static str, &'static str)> {
        vec![
            ("EVENT", event),
            ("DRAFT", "false"),
            ("BASE", base_ref),
            ("HEAD", head_ref),
            ("REF", reference),
        ]
    };
    let pr_into_line = plan_env("pull_request", "release/v0.4", "docs/x", "");
    let decide = |commit: &str, env: &[(&str, &str)]| {
        let (ok, values, summary) = s.run(plan.as_std_path(), &[], commit, env);
        assert!(ok, "the plan decides, always: {summary}");
        let parts: Vec<String> = serde_json::from_str::<Vec<Value>>(&values["rows"])
            .expect("rows")
            .iter()
            .map(|row| row["part"].as_str().expect("part").to_owned())
            .collect();
        (values, parts, summary)
    };
    let route = |values: &std::collections::BTreeMap<String, String>| -> String {
        values.get("route").cloned().unwrap_or_default()
    };
    // The line's head, whose tree a push run of the whole gate qualified.
    let line = s.commit_on(&base, |s| s.write("src/lib.rs", "pub fn line() {}\n"));
    let qualify_whole = |commit: &str, id: u64| {
        s.runs("ci.yml", commit, &[(id, "push", "owner/repo")]);
        s.jobs(id, &gate_jobs("whole", &legs), &[]);
    };
    qualify_whole(&line, 101);
    let pr_head = s.commit_on(&line, |s| s.write("README.md", "# Sample\n\nEdited.\n"));
    let pr_merge = s.merge(&line, &pr_head);
    let (values, parts, summary) = decide(&pr_merge, &pr_into_line);
    assert_eq!(
        (route(&values), values["docs"].as_str(), values["full"].as_str(), values["intel"].as_str()),
        ("docs".to_owned(), "true", "false", "false"),
        "§9.4: a README-only pull request into a release line takes the documentation route: {summary}"
    );
    assert_eq!(parts, vec!["honesty".to_owned()], "honesty, and no leg");
    assert_eq!(
        values["baseline"], line,
        "the route names its qualified baseline"
    );
    assert!(summary.contains("DOCS_ROUTE") && summary.contains("never stands for"));

    // Every other way: the gate the plan ran before the route existed.
    let whole: (String, Vec<String>) = ("full".to_owned(), legs.clone());
    let linux: (String, Vec<String>) = ("linux".to_owned(), legs.clone());
    let decided = |commit: &str, env: &[(&str, &str)]| {
        let (values, parts, summary) = decide(commit, env);
        ((route(&values), parts), summary)
    };
    let mixed_head = s.commit_on(&line, |s| {
        s.write("README.md", "# Sample\n\nEdited.\n");
        s.write("src/lib.rs", "pub fn mixed() {}\n");
    });
    let mixed = s.merge(&line, &mixed_head);
    let (got, summary) = decided(&mixed, &pr_into_line);
    assert_eq!(
        got, linux,
        "§9.4: documentation and code together: {summary}"
    );
    assert!(summary.contains("Not the documentation route") && summary.contains("src/lib.rs"));
    // Stale evidence: the line moved past the qualified commit by a change no
    // run qualified; the difference from the qualified tree holds it.
    let moved = s.commit_on(&line, |s| s.write("src/lib.rs", "pub fn moved() {}\n"));
    let stale_head = s.commit_on(&moved, |s| s.write("README.md", "# Sample\n\nStale.\n"));
    let stale = s.merge(&moved, &stale_head);
    let (got, summary) = decided(&stale, &pr_into_line);
    assert_eq!(got, linux, "§9.4: evidence for an older tree: {summary}");
    // The qualified commit more than four first-parent commits below.
    let mut deep = line.clone();
    let mut landings = Vec::new();
    for step in 0..4 {
        // Documentation only: a wider walk would reach the qualified commit
        // and route the pull request.
        deep = s.commit_on(&deep, |s| {
            s.write("README.md", &format!("# Sample\n\nStep {step}.\n"));
        });
        landings.push(deep.clone());
    }
    let deep_head = s.commit_on(&deep, |s| s.write("README.md", "# Sample\n\nDeep.\n"));
    let deep_merge = s.merge(&deep, &deep_head);
    let (got, summary) = decided(&deep_merge, &pr_into_line);
    assert_eq!(
        got, linux,
        "§9.4: no qualified tree within four commits: {summary}"
    );
    assert!(summary.contains("no commit within reach below"));
    // The same landings, each with its own push run that passed the route:
    // a line that lands documentation after documentation keeps its
    // qualified baseline in reach (the lineage), and the difference is still
    // taken from that baseline's whole tree.
    for (index, landing) in landings.iter().enumerate() {
        let id = 600 + index as u64;
        s.runs("ci.yml", landing, &[(id, "push", "owner/repo")]);
        s.jobs(id, &gate_jobs("docs", &legs), &[]);
    }
    let (values, _, summary) = decide(&deep_merge, &pr_into_line);
    assert_eq!(
        (route(&values), values["baseline"].as_str()),
        ("docs".to_owned(), line.as_str()),
        "§9.4: consecutive documentation landings keep the baseline in reach: {summary}"
    );
    // A run that passed the route on a commit that changed code launders
    // nothing: the walk passes it, and the difference from the baseline holds
    // the code.
    let laundered = s.commit_on(&line, |s| s.write("src/lib.rs", "pub fn laundered() {}\n"));
    s.runs("ci.yml", &laundered, &[(650, "push", "owner/repo")]);
    s.jobs(650, &gate_jobs("docs", &legs), &[]);
    let on_laundered = s.commit_on(&laundered, |s| {
        s.write("README.md", "# Sample\n\nOn top.\n")
    });
    let on_laundered_merge = s.merge(&laundered, &on_laundered);
    let (got, summary) = decided(&on_laundered_merge, &pr_into_line);
    assert_eq!(
        got, linux,
        "§9.4: a route run on a code commit is no baseline: {summary}"
    );
    assert!(summary.contains("src/lib.rs"));
    // The lineage is bounded: 32 commits are walked at most, whatever they
    // are.
    let mut long = line.clone();
    for step in 0..32 {
        long = s.commit_on(&long, |s| {
            s.write("README.md", &format!("# Sample\n\nLong {step}.\n"));
        });
        let id = 700 + step as u64;
        s.runs("ci.yml", &long, &[(id, "push", "owner/repo")]);
        s.jobs(id, &gate_jobs("docs", &legs), &[]);
    }
    let long_head = s.commit_on(&long, |s| s.write("README.md", "# Sample\n\nLongest.\n"));
    let long_merge = s.merge(&long, &long_head);
    let (got, summary) = decided(&long_merge, &pr_into_line);
    assert_eq!(
        got, linux,
        "§9.4: the lineage walks 32 commits at most: {summary}"
    );
    // A release cut and a pull request into `main` run the whole gate.
    let (got, _) = decided(
        &pr_merge,
        &plan_env("pull_request", "release/v0.4", "cut/v0.4.6", ""),
    );
    assert_eq!(got, whole, "§9.4, §30.3: a release cut is never routed");
    let (got, _) = decided(&pr_merge, &plan_env("pull_request", "main", "docs/x", ""));
    assert_eq!(got, whole, "§9.4: a pull request into main is never routed");
    let (got, _) = decided(
        &pr_merge,
        &plan_env("pull_request", "feature/x", "docs/x", ""),
    );
    assert_eq!(
        got,
        (
            "stacked".to_owned(),
            vec!["honesty".to_owned(), "rest".to_owned()]
        ),
        "a stacked pull request is its development signal"
    );
    let (values, parts, _) = decide(
        &pr_merge,
        &[
            ("EVENT", "pull_request"),
            ("DRAFT", "true"),
            ("BASE", "release/v0.4"),
        ],
    );
    // A draft's plan, which only a dispatch reaches (the workflow skips the
    // plan of a draft's own event), is release/v0.5's nonqualifying signal:
    // honesty then `rest`, under no route the qualification accepts.
    assert_eq!(
        (route(&values), parts),
        (
            "none".to_owned(),
            vec!["honesty".to_owned(), "rest".to_owned()]
        ),
        "a draft plans no qualifying route"
    );
    // An unreadable provider is no evidence.
    let mut failing = pr_into_line.clone();
    failing.push(("STUB_FAIL", "1"));
    let (got, _) = decided(&pr_merge, &failing);
    assert_eq!(got, linux, "§9.4: a provider that cannot be read: the gate");
    // A run of another repository, of a draft or failed gate, and a run of
    // the documentation route are none of them a qualified baseline.
    for (what, repository, kind) in [
        ("a run of a fork", "fork/repo", "whole"),
        ("a run of the documentation route", "owner/repo", "docs"),
    ] {
        s.runs("ci.yml", &line, &[(102, "push", repository)]);
        s.jobs(102, &gate_jobs(kind, &legs), &[]);
        let (got, summary) = decided(&pr_merge, &pr_into_line);
        assert_eq!(got, linux, "§9.4: {what} qualifies no baseline: {summary}");
    }
    let mut failed = gate_jobs("whole", &legs);
    failed[3].1 = "failure".to_owned();
    s.runs("ci.yml", &line, &[(103, "push", "owner/repo")]);
    s.jobs(103, &failed, &[]);
    let (got, _) = decided(&pr_merge, &pr_into_line);
    assert_eq!(
        got, linux,
        "§9.4: a whole gate with a failed job qualifies nothing"
    );
    // The baseline qualified as a line commits it: a pull request head of the
    // tree passed the whole gate but Intel, and the push completed Intel.
    s.clear_stub();
    let feature = s.commit_on(&base, |s| s.write("src/lib.rs", "pub fn feature() {}\n"));
    let landed = s.merge(&base, &feature);
    assert_eq!(
        s.git(&["rev-parse", &format!("{landed}^{{tree}}")]),
        s.git(&["rev-parse", &format!("{feature}^{{tree}}")]),
        "the planted landing has its head's tree"
    );
    s.runs("ci.yml", &feature, &[(201, "pull_request", "owner/repo")]);
    s.jobs(201, &gate_jobs("linux", &legs), &[]);
    s.runs("ci.yml", &landed, &[(202, "push", "owner/repo")]);
    s.jobs(202, &gate_jobs("intel", &legs), &[]);
    let composite_head = s.commit_on(&landed, |s| s.write("README.md", "# Sample\n\nLanded.\n"));
    let composite = s.merge(&landed, &composite_head);
    let (values, _, summary) = decide(&composite, &pr_into_line);
    assert_eq!(
        route(&values),
        "docs",
        "§9.4: a baseline the line qualified: {summary}"
    );
    let mut lane_failed = gate_jobs("intel", &legs);
    for job in &mut lane_failed {
        if job.0 == INTEL_LANE {
            job.1 = "failure".to_owned();
        }
    }
    s.jobs(202, &lane_failed, &[]);
    let (got, _) = decided(&composite, &pr_into_line);
    assert_eq!(
        got, linux,
        "§9.4: Intel not completed on the line: not qualified"
    );
    s.jobs(202, &gate_jobs("intel", &legs), &[]);
    // The baseline without the classifier: the route starts only once a
    // qualified commit carries it.
    qualify_whole(&bare, 104);
    let bare_head = s.commit_on(&bare, |s| s.write("README.md", "# Sample\n\nBare.\n"));
    let bare_merge = s.merge(&bare, &bare_head);
    let (got, summary) = decided(&bare_merge, &pr_into_line);
    assert_eq!(got, linux, "§9.4: no classifier at the baseline: {summary}");
    assert!(summary.contains("carries no classifier"));
    // The widened classifier, proposed against a qualified line.
    qualify_whole(&base, 105);
    let tampered_merge = s.merge(&base, &tampered);
    let (got, _) = decided(&tampered_merge, &pr_into_line);
    assert_eq!(got, linux, "§9.4: a change to the classifier is the gate");

    // A push to a release line: the route, and the reuse of the route a
    // pull request head of the same tree passed.
    qualify_whole(&line, 101);
    let pushed = s.commit_on(&line, |s| s.write("README.md", "# Sample\n\nPushed.\n"));
    let push_line = plan_env("push", "", "", "release/v0.4");
    let (values, _, summary) = decide(&pushed, &push_line);
    assert_eq!(
        route(&values),
        "docs",
        "§9.4: a README-only push: {summary}"
    );
    let docs_head = s.commit_on(&line, |s| s.write("README.md", "# Sample\n\nReused.\n"));
    let docs_landed = s.merge(&line, &docs_head);
    s.runs("ci.yml", &docs_head, &[(301, "pull_request", "owner/repo")]);
    s.jobs(301, &gate_jobs("docs", &legs), &[]);
    let (values, parts, summary) = decide(&docs_landed, &push_line);
    assert_eq!(
        (route(&values), parts, values["verified"].as_str()),
        ("docs-reuse".to_owned(), vec![], "301"),
        "§9.4: the landing of a head that passed the route runs nothing: {summary}"
    );
    assert!(summary.contains("DOCS_TREE_REUSE") && summary.contains("not the whole gate"));
    let mut docs_failed = gate_jobs("docs", &legs);
    for job in &mut docs_failed {
        if job.0 == "documentation" {
            job.1 = "failure".to_owned();
        }
    }
    s.jobs(301, &docs_failed, &[]);
    let (values, _, _) = decide(&docs_landed, &push_line);
    assert_eq!(
        route(&values),
        "docs",
        "§9.4: a failed route on the head is run again"
    );
    let mut docs_widened = gate_jobs("docs", &legs);
    docs_widened.push(("just vv (rest)".to_owned(), "success".to_owned()));
    s.jobs(301, &docs_widened, &[]);
    let (values, _, _) = decide(&docs_landed, &push_line);
    assert_eq!(
        route(&values),
        "docs",
        "a route run with a job it does not expect is no reuse"
    );
    let (got, _) = decided(&pushed, &plan_env("push", "", "", "main"));
    assert_eq!(got, whole, "§9.4: a push to main is never routed");
    // A dispatch planned as a ready pull request into a release line (the
    // forward merge of a documentation change, dispatched by forward.yml).
    std::fs::write(
        s.stub.join("pulls.json"),
        json!([{"draft": false, "base": {"ref": "release/v0.5"}, "head": {"repo": {"full_name": "owner/repo"}}}])
            .to_string(),
    )
    .expect("pulls");
    let (values, _, summary) = decide(
        &pushed,
        &plan_env("workflow_dispatch", "", "", "forward/v04-to-v05-12345678"),
    );
    assert_eq!(
        route(&values),
        "docs",
        "§9.4: the dispatched forward merge: {summary}"
    );
    let (got, _) = decided(
        &pushed,
        &plan_env("workflow_dispatch", "", "", "cut/v0.4.6"),
    );
    assert_eq!(got, whole, "a dispatched release cut is the whole gate");
    std::fs::write(s.stub.join("pulls.json"), "[]").expect("pulls");

    // 3. The reproducibility job's route.
    fn repro_steps(full: &'static str, package: &'static str) -> [(&'static str, &'static str); 2] {
        [
            ("Reproduce every example", full),
            ("Package the crate twice (documentation route)", package),
        ]
    }
    s.runs("reproducibility.yml", &line, &[(401, "push", "owner/repo")]);
    s.jobs(
        401,
        &named(&[("repro", "success")]),
        &repro_steps("success", "skipped"),
    );
    let repro = |commit: &str, env: &[(&str, &str)]| -> String {
        let (ok, values, summary) = s.run(classifier.as_std_path(), &["repro-route"], commit, env);
        assert!(ok, "the reproducibility route decides, always: {summary}");
        values.get("route").cloned().unwrap_or_default()
    };
    assert_eq!(
        repro(&pushed, &push_line),
        "docs",
        "§9.4: a README-only push packages the crate"
    );
    assert_eq!(repro(&pr_merge, &pr_into_line), "docs");
    assert_eq!(
        repro(&mixed, &pr_into_line),
        "full",
        "§9.4: code rebuilds every example"
    );
    // The four documentation landings above `line`, without their own
    // reproducibility runs, put `line` out of reach; with a passed route run
    // each (the lineage), it is in reach again.
    assert_eq!(
        repro(&deep_merge, &pr_into_line),
        "full",
        "§9.4: four landings, no lineage"
    );
    // Runs that did not pass the route's step are no lineage.
    for (index, landing) in landings.iter().enumerate() {
        let id = 850 + index as u64;
        s.runs(
            "reproducibility.yml",
            landing,
            &[(id, "push", "owner/repo")],
        );
        s.jobs(
            id,
            &named(&[("repro", "success")]),
            &repro_steps("skipped", "skipped"),
        );
    }
    assert_eq!(
        repro(&deep_merge, &pr_into_line),
        "full",
        "§9.4: a skipped route step is no lineage"
    );
    for (index, landing) in landings.iter().enumerate() {
        let id = 800 + index as u64;
        s.runs(
            "reproducibility.yml",
            landing,
            &[(id, "push", "owner/repo")],
        );
        s.jobs(
            id,
            &named(&[("repro", "success")]),
            &repro_steps("skipped", "success"),
        );
    }
    assert_eq!(
        repro(&deep_merge, &pr_into_line),
        "docs",
        "§9.4: the reproducibility lineage keeps the baseline in reach"
    );
    assert_eq!(
        repro(&pr_merge, &plan_env("pull_request", "main", "docs/x", "")),
        "full",
        "§9.4: main reproduces every example"
    );
    s.jobs(
        401,
        &named(&[("repro", "success")]),
        &repro_steps("skipped", "success"),
    );
    assert_eq!(
        repro(&pushed, &push_line),
        "full",
        "§9.4: a run of the documentation route is no baseline of the recipe"
    );

    // 4. The final qualification, against planted results.
    let jobs_of_gate: Vec<&str> = vec![
        "plan",
        "honesty",
        "bootstrap-export",
        "vv",
        "vv-bootstrap",
        "atlas-prefix",
        "atlas-cert4",
        "atlas-l1",
        "atlas-census-tail",
        "atlas-cert4-replay",
        "atlas-closure",
        "atlas-l3",
        "atlas-join",
        "intel-construction",
        "intel-part",
        "intel-join",
        "windows-part",
        "windows-join",
        "macos-part",
        "macos-join",
        "linux-arm-part",
        "linux-arm-join",
        "docs",
    ];
    let needs = |passed: &[&str]| -> Value {
        let mut map = serde_json::Map::new();
        for job in &jobs_of_gate {
            let result = if passed.contains(job) {
                "success"
            } else {
                "skipped"
            };
            map.insert(
                (*job).to_owned(),
                json!({ "result": result, "outputs": {} }),
            );
        }
        Value::Object(map)
    };
    // The runs of section 2 stand: `line` is qualified by run 101 (a push run
    // of the whole gate on it), the head `feature` by run 201 (the whole gate
    // but Intel), and run 301 passed the route on the head `docs_landed`
    // lands. The qualification reads each run it rests on itself.
    s.jobs(301, &gate_jobs("docs", &legs), &[]);
    s.run_meta(101, &line, "push", "owner/repo");
    s.run_meta(201, &feature, "pull_request", "owner/repo");
    s.run_meta(301, &docs_head, "pull_request", "owner/repo");
    s.run_meta(302, &line, "push", "fork/repo");
    // The fork's run passed every job: only its repository refuses it.
    s.jobs(302, &gate_jobs("whole", &legs), &[]);
    let qualify_run = |commit: &str,
                       needs: &Value,
                       outputs: &[(&str, &str)],
                       event: &[(&str, &str)]|
     -> (bool, String) {
        let receipt = s.dir.join("../receipt.json");
        let _ = std::fs::remove_file(&receipt);
        let needs_text = needs.to_string();
        let mut env: Vec<(&str, &str)> = vec![("NEEDS", needs_text.as_str())];
        env.extend_from_slice(outputs);
        env.extend_from_slice(event);
        let receipt_text = receipt.to_string_lossy().to_string();
        env.push(("RECEIPT", receipt_text.as_str()));
        let (ok, _, summary) = s.run(qualify.as_std_path(), &[], commit, &env);
        let written = std::fs::read_to_string(&receipt).unwrap_or_default();
        (ok, if ok { written } else { summary })
    };
    let pr = |base_ref: &'static str, head_ref: &'static str| {
        vec![
            ("EVENT", "pull_request"),
            ("PR_BASE", base_ref),
            ("PR_HEAD", head_ref),
            ("REF", ""),
        ]
    };
    let push = |reference: &'static str| {
        vec![
            ("EVENT", "push"),
            ("PR_BASE", ""),
            ("PR_HEAD", ""),
            ("REF", reference),
        ]
    };
    let into_line = pr("release/v0.4", "docs/x");
    let every: Vec<&str> = jobs_of_gate.clone();
    let not_intel: Vec<&str> = jobs_of_gate
        .iter()
        .copied()
        .filter(|job| !job.starts_with("intel-"))
        .collect();
    let intel_jobs = vec![
        "plan",
        "honesty",
        "intel-construction",
        "intel-part",
        "intel-join",
    ];
    fn outputs_on<'a>(
        route: &'a str,
        full: &'a str,
        intel: &'a str,
        docs: &'a str,
        baseline: &'a str,
        verified: &'a str,
    ) -> Vec<(&'static str, &'a str)> {
        vec![
            ("ROUTE", route),
            ("FULL", full),
            ("INTEL", intel),
            ("DOCS", docs),
            ("BASELINE", baseline),
            ("VERIFIED", verified),
        ]
    }
    let outputs =
        |route: &'static str, full: &'static str, intel: &'static str, docs: &'static str| {
            outputs_on(route, full, intel, docs, &line, "7")
        };
    let valid: Vec<ValidQualification> = vec![
        (
            "FULL_GATE",
            base.as_str(),
            every.clone(),
            outputs("full", "true", "true", "false"),
            pr("main", "release/v0.4"),
        ),
        (
            "LINUX_GATE",
            base.as_str(),
            not_intel.clone(),
            outputs("linux", "true", "false", "false"),
            into_line.clone(),
        ),
        (
            "DOCS_ROUTE",
            pushed.as_str(),
            vec!["plan", "honesty", "docs"],
            outputs("docs", "false", "false", "true"),
            into_line.clone(),
        ),
        (
            "INTEL_COMPLETION",
            landed.as_str(),
            intel_jobs.clone(),
            outputs_on("intel", "false", "true", "false", "", "201"),
            push("release/v0.4"),
        ),
        (
            "DEVELOPMENT_SIGNAL",
            base.as_str(),
            vec!["plan", "honesty", "vv"],
            outputs("stacked", "false", "false", "false"),
            pr("feature/x", "docs/x"),
        ),
        (
            "VERIFIED_TREE_REUSE",
            line.as_str(),
            vec!["plan"],
            outputs_on("reuse", "false", "false", "false", "", "101"),
            push("release/v0.4"),
        ),
        (
            "DOCS_TREE_REUSE",
            docs_landed.as_str(),
            vec!["plan"],
            outputs_on("docs-reuse", "false", "false", "false", &line, "301"),
            push("release/v0.4"),
        ),
    ];
    for (receipt, commit, passed, out, event) in &valid {
        let (ok, written) = qualify_run(commit, &needs(passed), out, event);
        assert!(ok, "§9.4: {receipt} qualifies: {written}");
        let written: Value = serde_json::from_str(&written).expect("the receipt is JSON");
        assert_eq!(written["receipt"], *receipt);
        assert_eq!(
            written["whole_gate"],
            *receipt == "FULL_GATE",
            "only FULL_GATE is the whole gate"
        );
    }
    let docs_out = outputs("docs", "false", "false", "true");
    let docs_passed = vec!["plan", "honesty", "docs"];
    let mut plants: Vec<QualificationPlant> = Vec::new();
    let mut absent = needs(&docs_passed);
    absent.as_object_mut().expect("map").remove("docs");
    plants.push((
        "an absent job",
        pushed.as_str(),
        absent,
        docs_out.clone(),
        into_line.clone(),
        "not exactly the jobs".to_owned(),
    ));
    let mut extra = needs(&docs_passed);
    extra
        .as_object_mut()
        .expect("map")
        .insert("unknown".to_owned(), json!({"result": "success"}));
    plants.push((
        "a job the gate does not have",
        pushed.as_str(),
        extra,
        docs_out.clone(),
        into_line.clone(),
        "not exactly the jobs".to_owned(),
    ));
    for (what, job, result) in [
        ("a failed expected job", "docs", "failure"),
        ("a cancelled expected job", "honesty", "cancelled"),
        ("a skipped expected job", "docs", "skipped"),
        ("an unexpected job that ran", "vv", "success"),
        ("an unexpected job that failed", "atlas-join", "failure"),
        ("a failed plan", "plan", "failure"),
    ] {
        let mut planted = needs(&docs_passed);
        planted[job]["result"] = json!(result);
        let reason = format!("`{job}` concluded {result}");
        plants.push((
            what,
            pushed.as_str(),
            planted,
            docs_out.clone(),
            into_line.clone(),
            reason,
        ));
    }
    plants.push((
        "a docs route that claims the whole gate",
        pushed.as_str(),
        needs(&docs_passed),
        outputs("docs", "true", "false", "true"),
        into_line.clone(),
        "route `docs` with full or intel".to_owned(),
    ));
    plants.push((
        "a whole gate whose plan withheld Intel",
        base.as_str(),
        needs(&every),
        outputs("full", "true", "false", "false"),
        pr("main", "release/v0.4"),
        "route `full` without full, intel".to_owned(),
    ));
    plants.push((
        "a linux gate that skipped a host",
        base.as_str(),
        {
            let mut planted = needs(&not_intel);
            planted["windows-join"]["result"] = json!("skipped");
            planted
        },
        outputs("linux", "true", "false", "false"),
        into_line.clone(),
        "`windows-join` concluded skipped".to_owned(),
    ));
    plants.push((
        "a route the plan does not name",
        base.as_str(),
        needs(&every),
        outputs("", "true", "true", "false"),
        pr("main", "release/v0.4"),
        "no known route".to_owned(),
    ));
    plants.push((
        "a docs route without a baseline",
        pushed.as_str(),
        needs(&docs_passed),
        vec![
            ("ROUTE", "docs"),
            ("FULL", "false"),
            ("INTEL", "false"),
            ("DOCS", "true"),
        ],
        into_line.clone(),
        "without a baseline".to_owned(),
    ));
    plants.push((
        "a reuse that names no run",
        base.as_str(),
        needs(&["plan"]),
        vec![
            ("ROUTE", "reuse"),
            ("FULL", "false"),
            ("INTEL", "false"),
            ("DOCS", "false"),
        ],
        push("release/v0.4"),
        "without the run".to_owned(),
    ));
    // The plan is the candidate's own code: a plan changed to route itself
    // (or anything else beside the README) is refused here, by the code of
    // the baseline, and so is a reuse of a run that did not pass the route.
    let self_routed = s.commit_on(&line, |s| {
        s.write("README.md", "# Sample\n\nRouted.\n");
        s.write(".github/ci-plan.sh", "# a plan that routes everything\n");
    });
    plants.push((
        "a plan that routed a change of itself",
        self_routed.as_str(),
        needs(&docs_passed),
        docs_out.clone(),
        into_line.clone(),
        ".github/ci-plan.sh is not".to_owned(),
    ));
    // A baseline whose tree no run qualified in full (run 301 passed only the
    // route on it), against a candidate that differs from it only in the
    // README: only the evidence is missing.
    let on_unqualified = s.commit_on(&docs_head, |s| s.write("README.md", "# Sample\n\nAgain.\n"));
    plants.push((
        "a route against a baseline no run qualified",
        on_unqualified.as_str(),
        needs(&docs_passed),
        outputs_on("docs", "false", "false", "true", &docs_head, "7"),
        into_line.clone(),
        "no run of ci.yml qualified".to_owned(),
    ));
    plants.push((
        "a reuse of a run that is not the head's route",
        docs_landed.as_str(),
        needs(&["plan"]),
        outputs_on("docs-reuse", "false", "false", "false", &line, "999"),
        push("release/v0.4"),
        "is not a run of".to_owned(),
    ));
    // The receipt is bound to the event GitHub names, not to the plan: a plan
    // that misread the base or the head is refused (the review's plant was a
    // release line taken for a stacked base).
    for (what, receipt_route, passed, event, reason) in [
        (
            "a release-line pull request planned as stacked",
            outputs("stacked", "false", "false", "false"),
            vec!["plan", "honesty", "vv"],
            into_line.clone(),
            "may earn only LINUX_GATE DOCS_ROUTE GOVERNANCE_ROUTE, not DEVELOPMENT_SIGNAL",
        ),
        (
            "a pull request into main planned without Intel",
            outputs("linux", "true", "false", "false"),
            not_intel.clone(),
            pr("main", "release/v0.4"),
            "may earn only FULL_GATE, not LINUX_GATE",
        ),
        (
            "a release cut planned without Intel",
            outputs("linux", "true", "false", "false"),
            not_intel.clone(),
            pr("release/v0.4", "cut/v0.4.6"),
            "may earn only FULL_GATE, not LINUX_GATE",
        ),
        (
            "a push to main planned as documentation",
            outputs("docs", "false", "false", "true"),
            vec!["plan", "honesty", "docs"],
            push("main"),
            "not DOCS_ROUTE",
        ),
        (
            "a request planned as stacked with no pull request",
            outputs("stacked", "false", "false", "false"),
            vec!["plan", "honesty", "vv"],
            vec![
                ("EVENT", "workflow_dispatch"),
                ("PR_BASE", ""),
                ("PR_HEAD", ""),
                ("REF", "docs/x"),
            ],
            "not DEVELOPMENT_SIGNAL",
        ),
    ] {
        plants.push((
            what,
            pushed.as_str(),
            needs(&passed),
            receipt_route,
            event,
            reason.to_owned(),
        ));
    }
    // A reuse or an Intel completion rests on a run the qualification reads
    // itself: one that cannot be read, of another tree, of a fork, or that
    // was no whole gate is refused.
    for (what, commit, route, verified, passed, reason) in [
        (
            "a reuse of a run that does not exist",
            line.as_str(),
            "reuse",
            "999",
            vec!["plan"],
            "cannot be read",
        ),
        (
            "a reuse of a run of another tree",
            pushed.as_str(),
            "reuse",
            "101",
            vec!["plan"],
            "did not verify the tree",
        ),
        (
            "a reuse of a run of a fork",
            line.as_str(),
            "reuse",
            "302",
            vec!["plan"],
            "is no passed run of ci.yml",
        ),
        (
            "a reuse of the whole gate without Intel",
            landed.as_str(),
            "reuse",
            "201",
            vec!["plan"],
            "did not pass the whole gate",
        ),
        (
            "an Intel completion resting on a route run",
            docs_landed.as_str(),
            "intel",
            "301",
            intel_jobs.clone(),
            "did not pass the linux gate",
        ),
    ] {
        plants.push((
            what,
            commit,
            needs(&passed),
            outputs_on(
                route,
                "false",
                if route == "intel" { "true" } else { "false" },
                "false",
                "",
                verified,
            ),
            push("release/v0.4"),
            reason.to_owned(),
        ));
    }
    for (what, commit, planted, out, event, reason) in &plants {
        let (ok, summary) = qualify_run(commit, planted, out, event);
        assert!(
            !ok && summary.contains(reason.as_str()),
            "§9.4: the qualification refuses {what}: {summary}"
        );
    }
}

/// RP-14: what the workflows say about the route, read from the files.
pub(crate) fn impact_workflows(ci: &str, jobs: &[(String, String)]) {
    let root = support::repo_root();
    let read = |relative: &str| {
        std::fs::read_to_string(root.join(relative).as_std_path())
            .unwrap_or_else(|error| panic!("{relative}: {error}"))
    };
    let job = |name: &str| -> &str {
        &jobs
            .iter()
            .find(|(key, _)| key == name)
            .unwrap_or_else(|| panic!("§9.4: the job `{name}`"))
            .1
    };
    // The documentation route runs exactly the README cases outside honesty
    // and checks that both ran; the whole gate runs it too, so a whole-gate
    // run still passes every job.
    let docs = job("docs");
    assert!(
        docs.contains("    name: documentation\n")
            && docs.contains("    needs: [plan]\n")
            && docs.contains("    if: ${{ needs.plan.result == 'success' && (needs.plan.outputs.docs == 'true' || needs.plan.outputs.full == 'true' || needs.plan.outputs.route == 'governance') }}\n")
            && docs.contains("--exact conformance_rp_03 conformance_rp_11 conformance_rp_12 \\\n")
            && docs.contains("grep -E '^test result: ok\\. 3 passed; 0 failed; 0 ignored' ci-evidence/docs.txt"),
        "§9.4: the documentation route runs RP-03, RP-11 and RP-12 and proves all three ran"
    );
    // The final qualification needs every other job of the file, runs always
    // but on a draft, and reads the plan's route; its own list of jobs is the
    // file's.
    let qualification = job("qualification");
    let needs_line = qualification
        .lines()
        .find_map(|line| line.strip_prefix("    needs: ["))
        .and_then(|line| line.strip_suffix(']'))
        .expect("§9.4: the qualification names its needs");
    let mut needed: Vec<&str> = needs_line.split(", ").collect();
    needed.sort_unstable();
    let mut others: Vec<&str> = jobs
        .iter()
        .map(|(key, _)| key.as_str())
        .filter(|key| *key != "qualification")
        .collect();
    others.sort_unstable();
    assert_eq!(
        needed, others,
        "§9.4: the qualification needs every other job"
    );
    assert!(
        qualification.contains("    if: ${{ always() && (github.event_name != 'pull_request' || !github.event.pull_request.draft) }}\n")
            && qualification.contains("        run: .github/scripts/qualify-run.sh\n")
            && qualification.contains("          NEEDS: ${{ toJSON(needs) }}\n")
            && qualification.contains("          ROUTE: ${{ needs.plan.outputs.route }}\n")
            && qualification.contains("          EVENT: ${{ github.event_name }}\n")
            && qualification.contains("          PR_BASE: ${{ github.event.pull_request.base.ref }}\n")
            && qualification.contains("          PR_HEAD: ${{ github.event.pull_request.head.ref }}\n")
            && qualification.contains("      actions: read\n"),
        "§9.4: the qualification runs always and reads every result and the route"
    );
    let qualify = read(".github/scripts/qualify-run.sh");
    let listed = qualify
        .split_once("jobs=(")
        .and_then(|(_, rest)| rest.split_once(')'))
        .map(|(list, _)| list.split_whitespace().collect::<Vec<_>>())
        .expect("the qualification's list of jobs");
    let mut listed_sorted = listed.clone();
    listed_sorted.sort_unstable();
    assert_eq!(
        listed_sorted, others,
        "§9.4: the qualification's list is the file's jobs"
    );
    for output in ["route", "docs", "baseline", "verified"] {
        assert!(
            ci.contains(&format!(
                "      {output}: ${{{{ steps.plan.outputs.{output} }}}}\n"
            )),
            "§9.4: the plan names `{output}`"
        );
    }
    // The reproducibility job decides its route first and names which recipe
    // ran; the forward merge regenerates everything but a documentation-only
    // merge, which it dispatches the gate on.
    let repro = read(".github/workflows/reproducibility.yml");
    assert!(
        repro.contains("        run: .github/ci-impact.sh repro-route\n")
            && repro.contains("      actions: read\n")
            && repro.contains("      - name: Package the crate twice (documentation route)\n        if: ${{ steps.route.outputs.route == 'docs' }}\n")
            && repro.contains("cmp \"$a\"/package/lexlean-*.crate \"$b\"/package/lexlean-*.crate")
            && repro.contains("test \"$(bash .github/ci-impact.sh admit-as repro \"$BASELINE\" HEAD)\" = docs\n"),
        "§9.4: the reproducibility job routes from the classifier and compares two packages"
    );
    let forward = read(".github/workflows/forward.yml");
    assert!(
        forward.contains("    if: needs.merge.outputs.clean == 'true' && needs.merge.outputs.docs != 'true'\n    uses: ./.github/workflows/regenerate.yml")
            && forward.contains("    if: needs.merge.outputs.clean == 'true' && needs.merge.outputs.docs == 'true'\n")
            && forward.contains("bash .github/ci-impact.sh classify-as \"$COMMIT^1\" \"$COMMIT\"")
            && forward.contains("run: gh workflow run ci.yml --repo \"$REPO\" --ref \"$BRANCH\""),
        "§9.4: the forward merge skips only a documentation-only regeneration and still dispatches the gate"
    );
    // The classifier's list of documentation paths is the audited one, and
    // the link audit reads each of them.
    // Each documentation class of the inventory is confined, in the
    // classifier, to the shape of path its audit covered; the inventory the
    // classifier reads is the one the documentation job checks.
    let classifier = read(".github/ci-impact.sh");
    assert!(
        classifier.contains("\ninventory_path=.github/documentation-inventory.tsv\n")
            && classifier.contains("    readme) [ \"$2\" = README.md ] ;;\n")
            && classifier.contains("      case \"${2,,}\" in docs/readme.md|docs/adr|docs/adr/*|docs/architecture|docs/architecture/*) return 1 ;; esac\n      case \"$2\" in docs/*.md) return 0 ;; esac; return 1 ;;\n")
            && classifier.contains("    logo) [ \"$2\" = assets/lexlean-logo.png ] || [ \"$2\" = assets/lexlean-logo.svg ] ;;\n")
            && classifier.contains("  if ! load_inventory \"$base_tree\"; then\n"),
        "§9.4: the documentation paths are the audited ones; another needs its audit"
    );
    assert!(
        docs.contains(
            "        run: python3 .github/scripts/check_documentation_inventory.py HEAD\n"
        ),
        "§9.4: the documentation job checks the inventory the classifier reads"
    );
    // Honesty and the documentation job both need only the plan, so a run on
    // the route waits for the slower of the two, never their sum.
    assert!(
        job("honesty").contains("    needs: [plan]\n"),
        "§9.4: honesty needs only the plan, beside the documentation job"
    );
    let audit = read("xtask/src/audit.rs");
    assert!(
        audit.contains("pub const LINKED_DOCUMENTS: [&str; 1] = [\"README.md\"];")
            && audit.contains("(\"assets/lexlean-logo.png\", \"png\"),")
            && audit.contains("(\"assets/lexlean-logo.svg\", \"svg\"),")
            && audit.contains("pub const LINKED_TREES: [&str; 1] = [\"docs/\"];")
            && read("xtask/src/codegen.rs").contains("crate::audit::audit_documentation(root)?;"),
        "§9.4: validate-model audits the links of every documentation path"
    );
    // The readers of each documentation path, as the route's audit found
    // them (VERIFICATION.md): every source of the workspace, the workflows
    // and the scripts that names one must be listed here with the job of the
    // route that runs it, or the path taken off the route, before it lands.
    // A reader that selects files by extension rather than by name is not
    // found this way; the audit records each.
    let readers: &[(&str, &str, &str)] = &[
        (
            "lexlean-logo",
            "xtask/src/audit/tests.rs",
            "the audits' plants",
        ),
        (
            "README.md",
            ".github/scripts/test-forward-merge.sh",
            "the forward merge's documentation cases",
        ),
        (
            "docs/",
            ".github/scripts/test-forward-merge.sh",
            "the forward merge's documentation cases",
        ),
        ("README.md", ".github/ci-impact.sh", "the classifier's list"),
        (
            "README.md",
            ".github/workflows/ci.yml",
            "the route's description",
        ),
        (
            "README.md",
            ".github/workflows/reproducibility.yml",
            "the route's description",
        ),
        (
            "README.md",
            "crates/conformance/src/cases/ci_impact.rs",
            "this case",
        ),
        (
            "README.md",
            "crates/conformance/src/cases/repository.rs",
            "documentation: RP-11, RP-12",
        ),
        (
            "README.md",
            "crates/conformance/src/meta.rs",
            "honesty: the R2 vocabulary",
        ),
        (
            "README.md",
            "crates/conformance/src/oracle.rs",
            "its own scratch README",
        ),
        (
            "README.md",
            "crates/lexlean/Cargo.toml",
            "documentation: RP-12 packages it",
        ),
        (
            "README.md",
            "xtask/src/audit.rs",
            "honesty: audit-documentation",
        ),
        (
            "README.md",
            "xtask/src/audit/tests.rs",
            "the audits' plants",
        ),
        ("docs/", ".github/ci-impact.sh", "the classifier's list"),
        (
            "docs/",
            "crates/conformance/src/cases/ci_impact.rs",
            "this case",
        ),
        (
            "docs/",
            "crates/conformance/src/cases/oracle.rs",
            "a scratch project's docs/",
        ),
        (
            "docs/",
            "crates/conformance/src/cases/security.rs",
            "a scratch project's docs/",
        ),
        (
            "docs/",
            "xtask/src/audit.rs",
            "honesty: audit-documentation",
        ),
        ("docs/", "xtask/src/audit/tests.rs", "the audits' plants"),
        (
            "lexlean-logo",
            ".github/ci-impact.sh",
            "the classifier's list",
        ),
        (
            "lexlean-logo",
            "xtask/src/audit.rs",
            "honesty: audit-documentation holds each logo to its type",
        ),
        (
            "lexlean-logo",
            "crates/conformance/src/cases/ci_impact.rs",
            "this case",
        ),
        // release/v0.5's own readers (NS-06): the audit that no hand-written
        // document restates a registered statement, which validate-model
        // runs in honesty over the real README.md, and its case, which plants
        // a restated statement into a scratch copy's README.md to see the
        // audit refuse it, so its verdict is the audit's, not the text's.
        (
            "README.md",
            "crates/model/src/authority.rs",
            "honesty: validate-model's audit-source-authority",
        ),
        (
            "README.md",
            "crates/conformance/src/cases/normative_source.rs",
            "NS-06: a plant in a scratch copy; the audit itself runs in honesty",
        ),
        // The inventory's check reads the three classes' paths, and its cases
        // plant them in a temporary repository of their own (#598).
        (
            "README.md",
            ".github/scripts/check_documentation_inventory.py",
            "documentation: the inventory's check",
        ),
        (
            "docs/",
            ".github/scripts/check_documentation_inventory.py",
            "documentation: the inventory's check",
        ),
        (
            "lexlean-logo",
            ".github/scripts/check_documentation_inventory.py",
            "documentation: the inventory's check",
        ),
        (
            "README.md",
            ".github/scripts/test_documentation_inventory.py",
            "honesty: the classes' plants, in a temporary repository",
        ),
        (
            "docs/",
            ".github/scripts/test_documentation_inventory.py",
            "honesty: the classes' plants, in a temporary repository",
        ),
        (
            "lexlean-logo",
            ".github/scripts/test_documentation_inventory.py",
            "honesty: the classes' plants, in a temporary repository",
        ),
        (
            "README.md",
            ".github/scripts/architecture_coverage.py",
            "architecture coverage: report-only policy reader or synthetic test; not a docs-route authority",
        ),
        (
            "docs/",
            ".github/scripts/architecture_coverage.py",
            "architecture coverage: report-only policy reader or synthetic test; not a docs-route authority",
        ),
        (
            "docs/",
            ".github/scripts/test_architecture_coverage.py",
            "architecture coverage: report-only policy reader or synthetic test; not a docs-route authority",
        ),
        (
            "docs/",
            ".github/scripts/architecture_gate.py",
            "protected admission policy classification",
        ),
        (
            "docs/",
            ".github/scripts/architecture_governance_scope.py",
            "trusted governance scope exclusion",
        ),
        (
            "README.md",
            ".github/scripts/architecture_impact.py",
            "architecture policy path classification",
        ),
        (
            "docs/",
            ".github/scripts/architecture_impact.py",
            "architecture policy path classification",
        ),
        (
            "README.md",
            ".github/scripts/test_architecture_ci_routing.py",
            "synthetic routing fixture",
        ),
        (
            "docs/",
            ".github/scripts/test_architecture_ci_routing.py",
            "synthetic routing fixture",
        ),
        (
            "docs/",
            ".github/scripts/test_architecture_gate.py",
            "synthetic admission fixture",
        ),
        (
            "README.md",
            ".github/scripts/test_architecture_impact.py",
            "synthetic impact fixture",
        ),
        (
            "docs/",
            ".github/scripts/test_architecture_impact.py",
            "synthetic impact fixture",
        ),
        // #629's relocker test (#644) writes a tracked `README.md` of its own
        // temporary repository to see the relocker put it back; it never
        // reads this repository's.
        (
            "README.md",
            ".github/scripts/test_relock_behavior.py",
            "a file of the test's temporary repository, not this one's",
        ),
    ];
    let mut files = Vec::new();
    for directory in ["crates", "xtask", ".github"] {
        for entry in walkdir::WalkDir::new(root.join(directory).as_std_path())
            .into_iter()
            .filter_entry(|entry| {
                let name = entry.file_name().to_string_lossy();
                name != "target"
                    && name != "fixtures"
                    && name != "expected"
                    && name != "__pycache__"
            })
            .flatten()
        {
            let is_source = entry.path().extension().is_some_and(|extension| {
                ["rs", "toml", "sh", "py", "yml"]
                    .iter()
                    .any(|e| extension == *e)
            });
            if entry.file_type().is_file() && is_source {
                files.push(entry.path().to_path_buf());
            }
        }
    }
    files.push(root.join("Justfile").into_std_path_buf());
    let mut found: Vec<(String, String)> = Vec::new();
    for needle in ["README.md", "docs/", "lexlean-logo"] {
        for path in &files {
            let text = std::fs::read_to_string(path).unwrap_or_default();
            let names = text.match_indices(needle).any(|(index, _)| {
                let before = text[..index].chars().next_back();
                // A longer name (`bootstrap/README.md`, `mydocs/`) is another
                // document.
                !matches!(before, Some(c) if c.is_alphanumeric() || c == '_' || c == '-' || (c == '/' && needle == "docs/"))
                    && !(needle == "README.md" && text[..index].ends_with("bootstrap/"))
            });
            if names {
                let relative = path
                    .strip_prefix(root.as_std_path())
                    .expect("inside the root")
                    .to_string_lossy()
                    .replace('\\', "/");
                found.push((needle.to_owned(), relative));
            }
        }
    }
    found.sort();
    let mut known: Vec<(String, String)> = readers
        .iter()
        .map(|(needle, path, _)| ((*needle).to_owned(), (*path).to_owned()))
        .collect();
    known.sort();
    assert_eq!(
        found, known,
        "§9.4: every reader of a documentation path is on the documentation route (and is listed here with the job that runs it)"
    );
}
