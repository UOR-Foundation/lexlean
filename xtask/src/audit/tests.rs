use super::{dependency_roles, gather, SKIP_DIRS};

#[test]
fn source_audits_exclude_only_repository_relative_generated_paths() {
    let temporary = tempfile::tempdir().expect("temporary repository");
    for ancestor in SKIP_DIRS {
        for basename in ["repository", ancestor] {
            let root = temporary.path().join(ancestor).join(basename);
            std::fs::create_dir_all(root.join("crates/source")).unwrap();
            std::fs::write(root.join("crates/source/main.rs"), "source").unwrap();
            std::fs::write(root.join("crates/source/other.txt"), "not selected").unwrap();
            std::fs::write(root.join("README.md"), "root document").unwrap();
            for generated in SKIP_DIRS {
                let nested = root.join("crates/source").join(generated);
                std::fs::create_dir_all(&nested).unwrap();
                std::fs::write(nested.join("generated.rs"), "generated").unwrap();
            }
            let mut selected = Vec::new();
            gather(&root, &["crates"], &[".rs"], &mut selected);
            assert_eq!(
                selected,
                [root.join("README.md"), root.join("crates/source/main.rs")],
                "ancestor {ancestor}, basename {basename}"
            );
        }
    }
}

const MANIFEST: &str = r#"
[dependencies]
camino = { workspace = true }
fs4 = { workspace = true }

[target.'cfg(unix)'.dependencies]
rustix = { workspace = true }

[dev-dependencies]
proptest = { workspace = true }
"#;

const SPEC: &str = "\n### 8.5 Required implementation dependencies\n\n| Dependency | Role |\n| --- | --- |\n| `camino` | UTF-8 path handling |\n| `fs4` | file locking |\n| `rustix` | process-group signalling |\n\n---\n\n## 9. Root tooling\n| `unrelated` | not in the section |\n";

#[test]
fn every_shipped_dependency_has_a_role_and_every_role_a_dependency() {
    assert_eq!(dependency_roles(MANIFEST, SPEC).expect("agree"), 3);
    // A dependency of any target and no role: refused, by name.
    let added = MANIFEST.replace(
        "[dev-dependencies]",
        "[target.'cfg(windows)'.dependencies]\nwinapi = \"0.3\"\n\n[dev-dependencies]",
    );
    let error = dependency_roles(&added, SPEC).expect_err("no role");
    assert!(error.to_string().contains("`winapi`"), "{error}");
    // A role and no dependency: refused, by name.
    let removed = MANIFEST.replace("fs4 = { workspace = true }\n", "");
    let error = dependency_roles(&removed, SPEC).expect_err("no dependency");
    assert!(error.to_string().contains("`fs4`"), "{error}");
    // A development dependency needs no role.
    assert!(!SPEC.contains("proptest"));
    // Not vacuous: a SPEC without the table is refused, not passed.
    let error = dependency_roles(MANIFEST, "no section").expect_err("no table");
    assert!(error.to_string().contains("no table"), "{error}");
}

#[test]
fn every_relative_link_of_a_linked_document_resolves() {
    let temporary = tempfile::tempdir().expect("temporary repository");
    let root = temporary.path();
    std::fs::create_dir_all(root.join("examples/demo/src")).unwrap();
    std::fs::write(root.join("examples/demo/src/Main.lex.tex"), "x").unwrap();
    std::fs::create_dir_all(root.join("assets")).unwrap();
    std::fs::write(root.join("assets/logo.png"), "x").unwrap();
    std::fs::write(root.join("SPEC.md"), "x").unwrap();
    let good = "# Title\n\n## Capabilities and limits\n\n\
        See [the spec](SPEC.md#section), [the example](examples/demo/src/Main.lex.tex),\n\
        [the directory](examples/demo/), [a site](https://example.org/x), \
        [mail](mailto:a@b.c) and [below](#capabilities-and-limits).\n\
        ![logo](assets/logo.png \"The logo\")\n\
        <img src=\"assets/logo.png\" alt=\"\">\n\
        [ref]: examples/demo/src/Main.lex.tex\n\
        `[not a link](missing.md)`\n\
        ```text\n[not a link](missing.md)\n```\n";
    let (checked, violations) = super::documentation_violations(root, "README.md", good);
    assert!(violations.is_empty(), "{violations:?}");
    assert_eq!(checked, 9, "every link of the planted document is read");
    // Each plant is refused, by line and target.
    for (plant, problem) in [
        ("[gone](examples/demo/src/Gone.lex.tex)", "names no file"),
        ("[file as directory](SPEC.md/)", "names no directory"),
        ("![missing image](assets/missing.png)", "names no file"),
        ("[escape](../outside.md)", "leaves the repository"),
        ("[absolute](/SPEC.md)", "is absolute"),
        ("[anchor](#no-such-heading)", "names no heading"),
        ("<img src=\"assets/gone.png\">", "names no file"),
        ("[ref]: gone/", "names no directory"),
        ("[bad escape](SPEC%zz.md)", "malformed percent escape"),
    ] {
        let text = format!("{good}{plant}\n");
        let (_, violations) = super::documentation_violations(root, "README.md", &text);
        assert!(
            violations.len() == 1 && violations[0].contains(problem),
            "{plant}: {violations:?}"
        );
        assert!(
            violations[0].starts_with("README.md:14: "),
            "{violations:?}"
        );
    }
}

#[test]
fn links_resolve_against_what_git_tracks() {
    let temporary = tempfile::tempdir().expect("temporary repository");
    let root = temporary.path();
    let git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .current_dir(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?}");
    };
    git(&["init", "-q"]);
    write_logos(root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/lib.rs"), "x").unwrap();
    std::fs::write(root.join(".gitignore"), "target/\n").unwrap();
    std::fs::create_dir_all(root.join("target/debug")).unwrap();
    std::fs::write(root.join("target/debug/out"), "x").unwrap();
    std::fs::write(root.join("untracked.md"), "x").unwrap();
    std::fs::write(
        root.join("README.md"),
        "[lib](src/lib.rs) and [dir](src/)\n",
    )
    .unwrap();
    std::fs::write(root.join("AGENTS.md"), "# Agents\n").unwrap();
    git(&["add", "README.md", "AGENTS.md", "src/lib.rs", ".gitignore"]);
    super::audit_documentation(root).expect("tracked targets resolve");
    // A path on disk that Git does not track is no target, ignored or not.
    for plant in [
        "[build](target/)",
        "[out](target/debug/out)",
        "[new](untracked.md)",
    ] {
        std::fs::write(
            root.join("README.md"),
            format!("[lib](src/lib.rs)\n{plant}\n"),
        )
        .unwrap();
        let error = super::audit_documentation(root)
            .expect_err(plant)
            .to_string();
        assert!(
            error.contains("Git tracks") && error.contains("README.md:2"),
            "{plant}: {error}"
        );
    }
    // A README with no link is refused, not passed as having none broken.
    std::fs::write(root.join("README.md"), "# Plain text, no link\n").unwrap();
    let error = super::audit_documentation(root)
        .expect_err("no link")
        .to_string();
    assert!(error.contains("has no link"), "{error}");
}

#[test]
fn documents_under_docs_are_read_and_resolve_from_their_directory() {
    let temporary = tempfile::tempdir().expect("temporary repository");
    let root = temporary.path();
    let git = |args: &[&str]| {
        let status = std::process::Command::new("git")
            .current_dir(root)
            .args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args)
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?}");
    };
    git(&["init", "-q"]);
    write_logos(root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("docs/notes")).unwrap();
    std::fs::write(root.join("src/lib.rs"), "x").unwrap();
    std::fs::write(root.join("README.md"), "[lib](src/lib.rs)\n").unwrap();
    std::fs::write(root.join("AGENTS.md"), "# Agents, no link\n").unwrap();
    std::fs::write(
        root.join("docs/guide.md"),
        "[up](../src/lib.rs) and [sibling](notes/a.md)\n",
    )
    .unwrap();
    std::fs::write(root.join("docs/notes/a.md"), "[back](../guide.md)\n").unwrap();
    git(&["add", "-A"]);
    super::audit_documentation(root).expect("document-relative links resolve");
    // A link written from the root, in a document under docs/, is broken
    // where Markdown reads it, and is refused by document and line.
    std::fs::write(
        root.join("docs/notes/a.md"),
        "[back](../guide.md)\n[root](src/lib.rs)\n",
    )
    .unwrap();
    let error = super::audit_documentation(root)
        .expect_err("root-relative")
        .to_string();
    assert!(error.contains("docs/notes/a.md:2: `src/lib.rs`"), "{error}");
    // A document added under docs/ is read once Git tracks it.
    std::fs::write(root.join("docs/notes/a.md"), "[back](../guide.md)\n").unwrap();
    std::fs::write(root.join("docs/new.md"), "[gone](missing.md)\n").unwrap();
    super::audit_documentation(root).expect("an untracked document is not read");
    git(&["add", "docs/new.md"]);
    let error = super::audit_documentation(root)
        .expect_err("tracked")
        .to_string();
    assert!(error.contains("docs/new.md:1: `missing.md`"), "{error}");
}

#[test]
fn each_logo_keeps_its_type() {
    let png = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0];
    assert_eq!(super::image_problem(&png, "png"), None);
    assert_eq!(
        super::image_problem(b"<svg xmlns=\"x\"></svg>", "svg"),
        None
    );
    for (bytes, kind, problem) in [
        (&b"GIF89a"[..], "png", "PNG signature"),
        (&png[..7], "png", "PNG signature"),
        (&[0xff, 0xfe, b'<'][..], "svg", "not UTF-8"),
        (&b"<html></html>"[..], "svg", "no <svg>"),
        (&b"<svg><SCRIPT>x</SCRIPT></svg>"[..], "svg", "script"),
        (&b"<svg/>"[..], "gif", "no known type"),
    ] {
        let found = super::image_problem(bytes, kind).unwrap_or_default();
        assert!(found.contains(problem), "{kind}: {found:?}");
    }
    // The repository's own logos are of their types, and the list names both.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    for (image, kind) in super::DOCUMENTATION_IMAGES {
        let bytes = std::fs::read(root.join(image)).unwrap();
        assert_eq!(super::image_problem(&bytes, kind), None, "{image}");
    }
}

/// The route's logos, of their types, under `root`.
fn write_logos(root: &std::path::Path) {
    std::fs::create_dir_all(root.join("assets")).unwrap();
    std::fs::write(
        root.join("assets/lexlean-logo.png"),
        [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a],
    )
    .unwrap();
    std::fs::write(root.join("assets/lexlean-logo.svg"), "<svg/>\n").unwrap();
}

#[test]
fn a_code_span_with_non_ascii_text_hides_no_link_after_it() {
    // Codex review on #647: the span was skipped by a byte offset counted as
    // characters, so a span holding `λ → α` swallowed the link after it.
    let temporary = tempfile::tempdir().expect("temporary repository");
    let root = temporary.path();
    for line in [
        "`λ → α` [x](missing.md)\n",
        "`x` [x](missing.md)\n",
        "``a ` λ`` [x](missing.md)\n",
    ] {
        let (checked, violations) = super::documentation_violations(root, "README.md", line);
        assert_eq!(checked, 1, "{line}: the link after the span is read");
        assert!(
            violations.len() == 1 && violations[0].contains("`missing.md` names no file"),
            "{line}: {violations:?}"
        );
    }
}
