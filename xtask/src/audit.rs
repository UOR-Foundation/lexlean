//! The repository audits (SPEC.md §27.10). Crude on purpose: each reads the
//! source, finds the defect, and fails naming the rule it enforces.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::Fail;

const SKIP_DIRS: [&str; 5] = ["target", ".git", ".lexlean", "expected", "node_modules"];

#[cfg(test)]
mod tests;

fn gather(root: &Path, dirs: &[&str], extensions: &[&str], out: &mut Vec<PathBuf>) {
    for dir in dirs {
        let base = root.join(dir);
        if !base.exists() {
            continue;
        }
        for entry in walkdir::WalkDir::new(&base)
            .follow_links(false)
            .into_iter()
            .filter_entry(|entry| {
                !(entry.file_type().is_dir() && entry.path().join("CACHEDIR.TAG").is_file())
            })
            .flatten()
        {
            if entry.file_type().is_dir() {
                continue;
            }
            let path = entry.path();
            if path
                .strip_prefix(root)
                .expect("entry under audit root")
                .components()
                .any(|component| {
                    SKIP_DIRS.contains(&component.as_os_str().to_string_lossy().as_ref())
                })
            {
                continue;
            }
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if extensions.iter().any(|extension| name.ends_with(extension)) {
                out.push(path.to_path_buf());
            }
        }
    }
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            out.push(path);
        }
    }
    out.sort();
    out.dedup();
}

/// A decoded member of the committed native Atlas source graph.
struct AtlasSourceModule {
    path: PathBuf,
    name: String,
    source: String,
    core: lexlean::ir::core::CoreModule,
}

/// Decode the committed Atlas source graph itself. Every coverage gate enters
/// through this function because this source defines the released corpus.
fn atlas_source_cores(root: &Path) -> Result<Vec<AtlasSourceModule>, Fail> {
    let source_root = root.join("examples/uor-atlas/src");
    let mut paths: Vec<PathBuf> = walkdir::WalkDir::new(&source_root)
        .follow_links(false)
        .into_iter()
        .flatten()
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| entry.into_path())
        .filter(|path| path.to_string_lossy().ends_with(".lex.tex"))
        .collect();
    paths.sort();
    if paths.is_empty() {
        return Err(Fail::from(
            "R4: the native Atlas source graph is empty; its coverage audit is unarmed",
        ));
    }

    let mut modules = Vec::with_capacity(paths.len());
    for path in paths {
        let source = std::fs::read_to_string(&path)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let marker = "\\coredata{";
        if source.matches(marker).count() != 1 {
            return Err(Fail::from(format!(
                "R4: {} must contain exactly one native core payload",
                path.display()
            )));
        }
        let start = source.find(marker).expect("counted one marker") + marker.len();
        let tail = &source[start..];
        let end = tail.find("}\n\\end{coremodule}").ok_or_else(|| {
            Fail::from(format!(
                "R4: {} has no closed native core module",
                path.display()
            ))
        })?;
        let core = lexlean::ir::core::CoreModule::parse(&tail[..end], "1.0")
            .map_err(|reason| Fail::from(format!("R4: {}: {reason}", path.display())))?;
        let relative = path.strip_prefix(&source_root).map_err(|error| {
            Fail::from(format!(
                "R4: {} is outside the Atlas source root: {error}",
                path.display()
            ))
        })?;
        let name = relative
            .to_string_lossy()
            .strip_suffix(".lex.tex")
            .expect("filtered source suffix")
            .replace(['/', '\\'], ".");
        modules.push(AtlasSourceModule {
            path,
            name,
            source,
            core,
        });
    }
    Ok(modules)
}

/// The repository root files and dot-directories with a defined role
/// (SPEC.md §7): the audits read them too, so a deferral cannot park in
/// a manifest, a lint configuration, the Justfile, the container, or a
/// workflow.
///
/// §7 admits an additional file only when it has a defined role *and* the
/// repository audits include it, so every root file this repository adds
/// beyond the §7 tree is named here. A file added without its line would be
/// the one place in the tree a deferral could sit unread.
fn root_tooling(root: &Path, out: &mut Vec<PathBuf>) {
    for name in [
        "Cargo.toml",
        "deny.toml",
        "clippy.toml",
        "rustfmt.toml",
        "rust-toolchain.toml",
        "lean-toolchain",
        "Justfile",
        ".gitignore",
        ".gitattributes",
        ".dockerignore",
        "Dockerfile",
        ".cargo/config.toml",
        ".devcontainer/devcontainer.json",
    ] {
        let path = root.join(name);
        if path.is_file() {
            out.push(path);
        }
    }
    for entry in std::fs::read_dir(root.join(".github/workflows"))
        .into_iter()
        .flatten()
        .flatten()
    {
        if entry.path().is_file() {
            out.push(entry.path());
        }
    }
    out.sort();
    out.dedup();
}

/// Does `marker` occur in `line` outside every backtick-delimited span?
fn outside_code_spans(line: &str, marker: &str) -> bool {
    let mut at = 0usize;
    while let Some(position) = line[at..].find(marker) {
        let absolute = at + position;
        if line[..absolute].matches('`').count().is_multiple_of(2) {
            return true;
        }
        at = absolute + marker.len();
    }
    false
}

/// No two *spellable* entries share a surface in a channel (release plan
/// §2.4, which makes this the SPEC.md §30.2 compliance condition rather than
/// hygiene).
///
/// `fmt` emits a bare surface only when exactly one visible entry owns it in
/// that channel, so a second owner silently promotes a previously-bare
/// spelling to its qualified form and breaks the byte-identical canonical
/// output §30.2 requires. `structural` and `grammar` entries are excluded
/// because they are the parser's own layer: they are consumed as document
/// structure and never resolved as term atoms, which is why `-` can be both
/// `lexlean.core::hyphen` and `lexlean.std.nat::sub` today without either
/// losing a spelling. Those overlaps are counted and reported rather than
/// hidden, because §10 records disjointness as a snapshot a later entry can
/// reopen.
///
/// # Errors
/// Returns the colliding surface and its owners, or reports the gate armed
/// when no package carries a spellable form yet.
pub fn audit_surface_disjointness(_root: &Path) -> Result<(), Fail> {
    use lexlean::lexicon::entry::{Category, Channel};

    for language in lexlean::LANGUAGE_VERSIONS {
        let bootstrap = lexlean::lexicon::load_bootstrap_for(language)
            .map_err(|diagnostic| Fail::from(diagnostic.message.clone()))?;
        let ctx = lexlean::lexicon::package::LoadContext {
            language,
            forbidden_controls: &bootstrap.structural.forbidden_controls,
            max_scope_depth: 1024,
        };
        let mut spellable: std::collections::BTreeMap<(Channel, String), BTreeSet<String>> =
            std::collections::BTreeMap::new();
        let mut parser_layer: std::collections::BTreeMap<(Channel, String), BTreeSet<String>> =
            std::collections::BTreeMap::new();
        for row in &bootstrap.builtin_packages {
            let package =
                lexlean::lexicon::load_builtin_package(row, &ctx).map_err(|diagnostics| {
                    Fail::from(
                        diagnostics
                            .iter()
                            .map(|diagnostic| diagnostic.message.clone())
                            .collect::<Vec<String>>()
                            .join("; "),
                    )
                })?;
            for (entry_id, entry) in &package.entries {
                let qualified = format!("{}::{entry_id}", package.id);
                let parser_own = matches!(entry.category, Category::Structural | Category::Grammar);
                for form in &entry.forms {
                    for channel in [Channel::Text, Channel::Math] {
                        if !form.channel.covers(channel) {
                            continue;
                        }
                        let key = (channel, form.surface.clone());
                        if parser_own {
                            parser_layer
                                .entry(key)
                                .or_default()
                                .insert(qualified.clone());
                        } else {
                            spellable.entry(key).or_default().insert(qualified.clone());
                        }
                    }
                }
            }
        }
        if spellable.is_empty() {
            return Err(format!("R7: language {language} has no spellable builtin entry").into());
        }
        if let Some(((channel, surface), owners)) =
            spellable.iter().find(|(_, owners)| owners.len() > 1)
        {
            return Err(Fail::from(format!(
                "R7: language {language} surface `{surface}` is owned by {} entries in the {channel:?} channel ({}); `fmt` spells a surface bare only when one visible entry owns it, so a second owner changes canonical output and breaks §30.2 byte-compatibility",
                owners.len(),
                owners.iter().cloned().collect::<Vec<String>>().join(", ")
            )));
        }
        let overlaps = parser_layer
            .iter()
            .filter(|(key, _)| spellable.contains_key(key) || parser_layer[key].len() > 1)
            .count();
        println!(
            "audit-surface-disjointness: language {language}: {} spellable surfaces across {} builtin packages, no two entries share one in a channel; {overlaps} parser-layer overlap(s) recorded (R7)",
            spellable.len(),
            bootstrap.builtin_packages.len()
        );
    }
    Ok(())
}

/// The Atlas label registers partition the labels owned by the committed
/// native Atlas source, every live row has a source declaration, and no source
/// declaration claims a label the registers withhold.
///
/// The registers key on EXACT identifiers. That is the whole point of §2.8's
/// "exact-match semantics": `T57` is retracted while `T57a`..`T57c` are live,
/// `T10` is superseded while `T10a`..`T10c` are live, and `F8`..`F11` are
/// retracted while `F1`..`F7` and `F12` are live, so a register that matched by
/// prefix would reject exactly the live labels it exists to admit.
///
/// A label may be declared exactly once in the whole library, including twice
/// within one module: Lean permits `SpecSys.RC1` beside `RC1` because their
/// qualified names differ, but a pack entry denoting `RC1` then has two
/// constants to choose between, which is ambiguity rather than redundancy.
///
/// # Errors
/// Returns the offending label, or reports the gate armed when the registers
/// carry no row yet.
pub fn audit_atlas_registers(root: &Path) -> Result<(), Fail> {
    let path = root.join("language/uor/atlas-registers.toml");
    if !path.exists() {
        println!("audit-atlas-registers: no register file; the gate is armed by the first one");
        return Ok(());
    }
    let text = std::fs::read_to_string(&path)?;
    let data: toml::Value = text.parse()?;
    let list = |key: &str| -> BTreeSet<String> {
        data.get(key)
            .and_then(|value| value.as_array())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let rows = |key: &str| -> BTreeSet<String> {
        data.get(key)
            .and_then(|value| value.as_array())
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.get("label").and_then(|label| label.as_str()))
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    let entry = list("entry");
    let ambient = list("ambient");
    let non_denotable = list("non_denotable");
    let retracted = rows("retracted");
    let superseded = rows("superseded");
    if entry.is_empty() {
        println!("audit-atlas-registers: the entry register is empty; the gate is armed by the first row");
        return Ok(());
    }

    // The four dispositions are a partition: no label may carry two.
    let named: [(&str, &BTreeSet<String>); 5] = [
        ("entry", &entry),
        ("ambient", &ambient),
        ("non-denotable", &non_denotable),
        ("retracted", &retracted),
        ("superseded", &superseded),
    ];
    for (i, (left_name, left)) in named.iter().enumerate() {
        for (right_name, right) in named.iter().skip(i + 1) {
            if let Some(both) = left.intersection(right).next() {
                return Err(Fail::from(format!(
                    "R4: `{both}` is in both the {left_name} and {right_name} registers; §2.8 gives every label exactly one disposition"
                )));
            }
        }
    }

    // A declaration may not claim a label the registers withhold. Only the
    // final name segment is considered, so supporting declarations are not
    // forced into the document-label register.
    let withheld: BTreeSet<String> = retracted
        .iter()
        .chain(superseded.iter())
        .chain(non_denotable.iter())
        .cloned()
        .collect();
    let live: BTreeSet<String> = entry.iter().chain(ambient.iter()).cloned().collect();
    let cores = atlas_source_cores(root)?;
    let mut declared: BTreeMap<String, String> = BTreeMap::new();
    let mut lookalike: Vec<String> = Vec::new();
    for module in &cores {
        for declaration in
            lexlean::backend::core::environment_declarations(&module.core).map_err(|error| {
                Fail::from(format!("R4: {}: {}", module.path.display(), error.message))
            })?
        {
            let name = declaration
                .name
                .rsplit('.')
                .next()
                .unwrap_or(&declaration.name);
            if !is_label_shaped(name) {
                continue;
            }
            if withheld.contains(name) {
                return Err(Fail::from(format!(
                    "R4: the native Atlas source declares `{}`, which the registers withhold (retracted, superseded, or non-denotable)",
                    declaration.name
                )));
            }
            if live.contains(name) {
                if let Some(first) = declared.insert(name.to_owned(), declaration.name.clone()) {
                    return Err(Fail::from(format!(
                        "R4: `{name}` is declared as both `{first}` and `{}` in the native Atlas source; one label has one declaration",
                        declaration.name
                    )));
                }
            } else {
                lookalike.push(declaration.name.clone());
            }
        }
    }
    let missing: Vec<&str> = live
        .iter()
        .filter(|label| !declared.contains_key(label.as_str()))
        .map(String::as_str)
        .collect();
    if !missing.is_empty() {
        return Err(Fail::from(format!(
            "R4: the Atlas register has {} live label(s) absent from the native Atlas source: {}; a live source row is an obligation, not an optional description of what was migrated",
            missing.len(),
            missing.join(", ")
        )));
    }
    println!(
        "audit-atlas-registers: {} labels registered ({} entry, {} ambient, {} withheld), dispositions disjoint, all {} live labels rooted in the native Atlas source",
        entry.len() + ambient.len() + non_denotable.len() + retracted.len() + superseded.len(),
        entry.len(),
        ambient.len(),
        non_denotable.len() + retracted.len() + superseded.len(),
        entry.len() + ambient.len(),
    );
    if !lookalike.is_empty() {
        println!(
            "audit-atlas-registers: {} source name(s) are label-shaped support names rather than registered labels: {}",
            lookalike.len(),
            lookalike.join(", ")
        );
    }
    Ok(())
}

/// Is this identifier shaped like a document label --- one or two capitals then
/// digits, optionally with a lower-case suffix (`T57a`, `V65c`, `T59p0`)?
fn is_label_shaped(name: &str) -> bool {
    let letters = name.chars().take_while(char::is_ascii_uppercase).count();
    if letters == 0 || letters > 2 || name.len() == letters {
        return false;
    }
    let rest = &name[letters..];
    rest.starts_with(|c: char| c.is_ascii_digit())
        && rest.chars().all(|c| c.is_ascii_alphanumeric())
}

/// Every declaration reference in the frozen Atlas package names a declaration
/// owned by the native Atlas source, and every live source label has exactly
/// one entry referring to it (R2, R4).
///
/// The crate's own `builtin_lean_names_are_conservative_and_known` checks the
/// *shape* of these names and cannot check more: the shipped compiler carries
/// the language data, not the Lean sources, so nothing inside the crate can
/// see a project's source. This gate is the other half. Without it an entry could denote
/// `UorAtlas.Roots.T5` after `T5` was renamed or withdrawn, and the pack would
/// go on advertising a result the native corpus no longer owns.  A `lean`
/// denotation is also rejected: it would reverse the authority direction by
/// importing an independently authored Atlas module instead of naming a
/// declaration owned by the document.
///
/// It compares in both directions on purpose. A denotation with no
/// declaration is a claim with nothing behind it; a declaration with no entry
/// is a label the library proves and the pack silently withholds, which is the
/// same coverage lie told the other way round.
pub fn audit_atlas_denotations(root: &Path) -> Result<(), Fail> {
    let entries_dir = root.join("language/uor/atlas/entries");
    if !entries_dir.exists() {
        return Err(Fail::from(
            "R4: the frozen Atlas package is absent while the Atlas source is registered",
        ));
    }
    let cores = atlas_source_cores(root)?;
    let declared: BTreeSet<String> = cores
        .iter()
        .map(|module| {
            lexlean::backend::core::environment_declarations(&module.core).map_err(|error| {
                Fail::from(format!("R4: {}: {}", module.path.display(), error.message))
            })
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .map(|declaration| declaration.name.clone())
        .collect();

    // The registers, read before the entries so every entry's identity can be
    // checked against them. An entry's id carries its label -- `atlas-t57a` is
    // `T57a` -- and the label must be one the document still stands behind.
    // Checking the *denotation* instead would never reach a withdrawn label,
    // because the library does not declare one: the guard would be unreachable
    // and would sit there looking like protection it could not give.
    let registers = root.join("language/uor/atlas-registers.toml");
    let mut live_labels: Option<BTreeSet<String>> = None;
    let mut withdrawn: BTreeMap<String, String> = BTreeMap::new();
    if registers.exists() {
        let data: toml::Value = std::fs::read_to_string(&registers)?.parse()?;
        let mut live: BTreeSet<String> = BTreeSet::new();
        for key in ["entry", "ambient"] {
            if let Some(items) = data.get(key).and_then(toml::Value::as_array) {
                live.extend(items.iter().filter_map(|i| i.as_str()).map(str::to_owned));
            }
        }
        if let Some(items) = data.get("non_denotable").and_then(toml::Value::as_array) {
            for label in items.iter().filter_map(|i| i.as_str()) {
                withdrawn.insert(label.to_owned(), "non-denotable".to_owned());
            }
        }
        for (key, why) in [("retracted", "retracted"), ("superseded", "superseded")] {
            if let Some(items) = data.get(key).and_then(toml::Value::as_array) {
                for row in items {
                    if let Some(label) = row.get("label").and_then(toml::Value::as_str) {
                        withdrawn.insert(label.to_owned(), why.to_owned());
                    }
                }
            }
        }
        live_labels = Some(live);
    }

    // Every declaration reference the package makes.
    let mut files: Vec<PathBuf> = Vec::new();
    gather(
        root,
        &["language/uor/atlas/entries"],
        &[".toml"],
        &mut files,
    );
    // `gather` also sweeps the root's own `.md` files, so the extension filter
    // has to be reapplied here rather than trusted from the call.
    files.retain(|path| path.extension().is_some_and(|e| e == "toml"));
    files.sort();

    if declared.is_empty() || files.is_empty() {
        return Err(Fail::from(format!(
            "R4: audit-atlas-denotations scanned {} native declaration(s) and {} entry file(s); a gate that inspects nothing cannot pass",
            declared.len(),
            files.len()
        )));
    }
    let mut referenced: BTreeSet<String> = BTreeSet::new();
    for path in &files {
        let data: toml::Value = std::fs::read_to_string(path)?.parse()?;
        let Some(denotation) = data.get("denotation") else {
            continue;
        };
        let kind = denotation
            .get("kind")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        let module = denotation
            .get("module")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        let component = denotation
            .get("component")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        let bare = component.rsplit('.').next().unwrap_or_default().to_owned();
        let display = path.file_name().unwrap_or_default().to_string_lossy();
        // `atlas-t57a` names the label `T57a`: the leading run of letters is
        // the label's prefix and is upper case, the rest is as written. An id
        // with no digit names no label --- those are the entries for the
        // *objects* a live definition introduces, `atlas-presentation` for
        // `D17` and the rest of that chain, which the document does not label
        // and which are checked here only for having a real denotation.
        if let Some(stem) = display
            .strip_suffix(".toml")
            .and_then(|s| s.strip_prefix("atlas-"))
            .filter(|stem| stem.chars().any(|c| c.is_ascii_digit()))
        {
            let split = stem
                .find(|c: char| !c.is_ascii_alphabetic())
                .unwrap_or(stem.len());
            let label = format!("{}{}", stem[..split].to_ascii_uppercase(), &stem[split..]);
            if let Some(why) = withdrawn.get(&label) {
                return Err(Fail::from(format!(
                    "R2: `{display}` is an entry for `{label}`, which the register records as {why}; a document could cite it as though it stood"
                )));
            }
            if let Some(live) = &live_labels {
                if !live.contains(&label) {
                    return Err(Fail::from(format!(
                        "R2: `{display}` is an entry for `{label}`, which is not a live label of the document"
                    )));
                }
            }
        }
        if kind != "document" || module != "Atlas" {
            return Err(Fail::from(format!(
                "R2: `{display}` has `{kind}` denotation in `{module}`; frozen Atlas entries refer to declarations owned by the native `Atlas` document"
            )));
        }
        if !declared.contains(component) {
            return Err(Fail::from(format!(
                "R2: `{display}` refers to `{component}` in `{module}`, which the native Atlas source does not declare"
            )));
        }
        // One entry per label, counted among the label entries only. An object
        // entry denotes the same Lean declaration as the label that introduces
        // it --- `atlas-presentation` and `atlas-d17` both name
        // `UorAtlas.Blocks.D17` --- because the document labels the definition
        // and the definition introduces the object. That is two entries for one
        // declaration on purpose, and not two entries for one label.
        let label_entry = display
            .strip_suffix(".toml")
            .and_then(|s| s.strip_prefix("atlas-"))
            .is_some_and(|stem| stem.chars().any(|c| c.is_ascii_digit()));
        if label_entry && !referenced.insert(bare.clone()) {
            return Err(Fail::from(format!(
                "R4: `{bare}` is denoted by more than one label entry; one label, one entry"
            )));
        }
    }

    // The other direction: a live source label the frozen pack withholds.
    if let Some(live) = &live_labels {
        for label in live {
            if !referenced.contains(label) {
                return Err(Fail::from(format!(
                    "R4: the native Atlas source declares live label `{label}` and no frozen entry refers to it"
                )));
            }
        }
    }

    println!(
        "audit-atlas-denotations: {} live Atlas labels, every frozen declaration reference owned by the native Atlas source (R2, R4)",
        referenced.len()
    );
    Ok(())
}

/// The native Atlas module is the sole example entrypoint, every theorem root
/// is classified as proof data, and no frozen entry surface prefixes another
/// (R4, R7).
///
/// *Prefix-freeness.* A surface that is a prefix of another can be extended by
/// a word from any other visible package into a second complete parse, and the
/// document then has two linked interpretations (`LLP2002`). It is not
/// hypothetical: `T59p`'s surface followed by `std.nat`'s `zero` read as
/// `T59p0`, and the exhaustive module was rejected until every Atlas surface
/// was made prefix-free by a closing word. Surface disjointness is §2.4's
/// compatibility condition, and mere pairwise distinctness does not give it.
pub fn audit_atlas_exercise(root: &Path) -> Result<(), Fail> {
    let entries_dir = root.join("language/uor/atlas/entries");
    if !entries_dir.exists() {
        return Err(Fail::from(
            "R4: the frozen Atlas package is absent while the Atlas source is registered",
        ));
    }
    let mut files: Vec<PathBuf> = Vec::new();
    gather(
        root,
        &["language/uor/atlas/entries"],
        &[".toml"],
        &mut files,
    );
    files.retain(|path| path.extension().is_some_and(|e| e == "toml"));
    files.sort();
    if files.is_empty() {
        return Err(Fail::from(
            "R4: audit-atlas-exercise found no entry files; a gate that inspects nothing cannot pass"
                .to_owned(),
        ));
    }

    let mut surfaces: Vec<(String, String)> = Vec::new();
    for path in &files {
        let data: toml::Value = std::fs::read_to_string(path)?.parse()?;
        let id = data
            .get("id")
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        let surface = data
            .get("form")
            .and_then(toml::Value::as_array)
            .and_then(|forms| forms.first())
            .and_then(|form| form.get("surface"))
            .and_then(toml::Value::as_str)
            .unwrap_or_default()
            .to_owned();
        if id.is_empty() || surface.is_empty() {
            return Err(Fail::from(format!(
                "R4: {} has no id or no canonical surface",
                path.display()
            )));
        }
        surfaces.push((id, surface));
    }

    for (id, surface) in &surfaces {
        for (other_id, other) in &surfaces {
            if id != other_id && other.starts_with(&format!("{surface} ")) {
                return Err(Fail::from(format!(
                    "R7: `{id}`'s surface is a prefix of `{other_id}`'s; a following word from another package would make a second complete parse"
                )));
            }
        }
    }

    let config: toml::Value =
        std::fs::read_to_string(root.join("examples/uor-atlas/lexlean.toml"))?.parse()?;
    let entrypoints: Vec<&str> = config
        .get("entrypoints")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .collect();
    if entrypoints != ["src/Atlas.lex.tex"] {
        return Err(Fail::from(format!(
            "R4: the Atlas example entrypoints are {entrypoints:?}; the native Atlas source must be the sole coverage root"
        )));
    }

    let cores = atlas_source_cores(root)?;
    let atlas = cores
        .iter()
        .find(|module| module.name == "Atlas")
        .ok_or_else(|| {
            Fail::from("R4: the native Atlas source graph has no `Atlas` root module")
        })?;
    for module in &cores {
        if module.name != "Atlas" {
            let import = format!("\\importmodule{{{}}}", module.name);
            if !atlas.source.lines().any(|line| line == import) {
                return Err(Fail::from(format!(
                    "R4: the native Atlas root does not directly import `{}` from {}",
                    module.name,
                    module.path.display()
                )));
            }
        }
    }

    let mut declarations: BTreeMap<String, String> = BTreeMap::new();
    for module in &cores {
        if module
            .core
            .imports
            .iter()
            .any(|name| name == "UorAtlas" || name.starts_with("UorAtlas."))
        {
            return Err(Fail::from(format!(
                "R8: {} imports an independently authored Atlas module",
                module.path.display()
            )));
        }
        let proof_nodes: BTreeSet<usize> = module.core.proof_nodes.iter().copied().collect();
        for declaration in
            lexlean::backend::core::environment_declarations(&module.core).map_err(|error| {
                Fail::from(format!("R4: {}: {}", module.path.display(), error.message))
            })?
        {
            if let Some(first) =
                declarations.insert(declaration.name.clone(), module.path.display().to_string())
            {
                return Err(Fail::from(format!(
                    "R4: native Atlas declaration `{}` occurs in both {first} and {}",
                    declaration.name,
                    module.path.display()
                )));
            }
            if matches!(declaration.kind, lexlean::ir::core::CoreDeclKind::Theorem)
                && !declaration
                    .value
                    .is_some_and(|value| proof_nodes.contains(&value))
            {
                return Err(Fail::from(format!(
                    "R4: native Atlas theorem `{}` has no classified proof root in {}",
                    declaration.name,
                    module.path.display()
                )));
            }
        }
    }

    println!(
        "audit-atlas-exercise: {} frozen entries are prefix-free; the sole Atlas entrypoint directly roots {} native modules owning {} declarations and all theorem proofs (R4, R7, R8)",
        surfaces.len(),
        cores.len(),
        declarations.len()
    );
    Ok(())
}

/// An authority cites something this repository does not establish, so no row
/// may name repository content (R2, SPEC.md §27.4).
///
/// The distinction is the one AGENTS.md draws: a claim about a dependency
/// belongs to that dependency, and a claim about what is in this tree is a
/// `build` claim with a conformance ID, not a `some-true` citation. The check
/// reads the citation up to its first semicolon --- its primary reference ---
/// because a legitimate row may go on to name repository fixtures as the
/// evidence a third party compares against, which `PRINT-AXIOMS-4-32-2` does.
///
/// # Errors
/// Returns the offending row, or reports the gate armed when no row exists.
pub fn audit_authority_scope(root: &Path) -> Result<(), Fail> {
    let text = std::fs::read_to_string(root.join("model/authorities.toml"))?;
    let data: toml::Value = text.parse()?;
    let Some(rows) = data.get("authority").and_then(|value| value.as_array()) else {
        println!("audit-authority-scope: no authority row; the gate is armed by the first one");
        return Ok(());
    };
    if rows.is_empty() {
        println!(
            "audit-authority-scope: the register is empty; the gate is armed by the first row"
        );
        return Ok(());
    }
    for row in rows {
        let id = row
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("<unnamed>");
        let citation = row
            .get("citation")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let primary = citation.split(';').next().unwrap_or_default().trim();
        if primary.to_ascii_lowercase().contains("in this repository") {
            return Err(Fail::from(format!(
                "R2: authority `{id}` cites repository content; what this repository builds is a `build` claim with a conformance ID, never a `some-true` citation (§27.4)"
            )));
        }
        for word in primary.split(|c: char| c.is_whitespace() || c == ',') {
            let candidate = word.trim_matches(|c: char| {
                !c.is_ascii_alphanumeric() && c != '/' && c != '.' && c != '-' && c != '_'
            });
            if candidate.is_empty() || !candidate.contains('/') || candidate.contains("://") {
                continue;
            }
            if root.join(candidate).exists() {
                return Err(Fail::from(format!(
                    "R2: authority `{id}` cites `{candidate}`, which is a path in this repository; an authority is what this repository does not establish (§27.4)"
                )));
            }
        }
    }
    println!(
        "audit-authority-scope: {} authority rows, none cites repository content (R2)",
        rows.len()
    );
    Ok(())
}

/// §17.19: the differential oracle is validation evidence and no input to
/// any identity, verified artifact, attestation, or optimality certificate.
/// The audit reads everything those are computed from and fails on a mention
/// of the oracle; a scan that read nothing has not passed.
///
/// # Errors
/// Returns the first file that names the oracle.
pub fn audit_oracle_isolation(root: &Path) -> Result<(), Fail> {
    let scanned = repo_model::isolation::scan(root)?;
    println!(
        "audit-oracle-isolation: {} files in {} roots name no part of the oracle (R2, §17.19)",
        scanned.files,
        scanned.per_root.len()
    );
    Ok(())
}

/// AR-15 (§21.1): every identity is a BLAKE3 κ-label, and the 256-bit SHA-2
/// digest appears only where a format LexLean does not own requires it
/// (`repo_model::hashes`, shared with the case that plants each defect).
pub fn audit_hashes(root: &Path) -> Result<(), Fail> {
    let files = repo_model::hashes::scan(root)?;
    println!(
        "audit-hashes: {files} files hold no SHA-2 digest outside the {} sanctioned external formats (AR-15)",
        repo_model::hashes::ALLOWED.len()
    );
    Ok(())
}

/// R4: nothing is deferred. The markers are spelled in halves so this gate
/// can scan its own source; exempting the file would put a hole exactly
/// where a deferral parked in a gate would sit.
///
/// The scope is every text file of the repository the gate can read: the
/// root documents, the workflows and the scripts and JSON beside them, the
/// devcontainer, and the API, oracle, and tooling data, besides the crates and
/// projects. A deferral parked in prose is as much a deferral as one in a
/// comment, so the prose markers (phrases that put work in the future)
/// are read as well (the list below spells them in halves). The one exception
/// is a vendored authority copy: a text pinned by digest (R6) is the
/// authority's words, not ours, so rewording it would falsify the citation.
/// The path comes from the row that vendors it, never from a list here.
pub fn audit_deferral(root: &Path, model: &repo_model::Model) -> Result<(), Fail> {
    let markers = [
        concat!("TO", "DO"),
        concat!("FIX", "ME"),
        concat!("XX", "X"),
        concat!("unimplemented", "!"),
        concat!("to", "do!"),
        concat!("for ", "now"),
        concat!("later ", "version"),
        concat!("not ", "yet"),
        concat!("later ", "release"),
        concat!("in a ", "later"),
        concat!("event", "ually"),
        concat!("follow ", "in"),
    ];
    let vendored: BTreeSet<PathBuf> = model
        .authorities
        .authority
        .iter()
        .filter_map(|row| row.vendored.as_ref())
        .map(|path| root.join(path))
        .collect();
    let mut files = Vec::new();
    gather(
        root,
        &[
            "crates",
            "xtask",
            "language",
            "schemas",
            "features",
            "examples",
            "model",
            "spec",
            "tests",
            "lean",
            "compiler",
            "stdlib",
            "std-models",
            "std-reasoning",
            "kappa",
            "bootstrap",
            "api",
            "oracle",
            "tooling",
            ".github",
            ".devcontainer",
        ],
        &[
            ".rs",
            ".toml",
            ".json",
            ".md",
            ".feature",
            ".lex.tex",
            ".lean",
            ".txt",
            ".sh",
            ".yml",
            "Dockerfile",
        ],
        &mut files,
    );
    root_tooling(root, &mut files);
    // The root documents, which no directory above reaches.
    for entry in std::fs::read_dir(root).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_file() && path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }
    // Executables under fixture toolchains carry no extension.
    for entry in walkdir::WalkDir::new(root.join("tests"))
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        let path = entry.path();
        if entry.file_type().is_file()
            && path
                .components()
                .any(|part| part.as_os_str() == "toolchain")
        {
            files.push(path.to_path_buf());
        }
    }
    files.sort();
    files.dedup();
    let mut violations = Vec::new();
    let mut in_fence = false;
    for path in files {
        if vendored.contains(&path) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let is_markdown = rel.ends_with(".md");
        in_fence = false;
        for (index, line) in text.lines().enumerate() {
            if is_markdown && line.trim_start().starts_with("```") {
                in_fence = !in_fence;
                continue;
            }
            if is_markdown && in_fence {
                continue;
            }
            for marker in markers {
                if line.contains(marker) && (!is_markdown || outside_code_spans(line, marker)) {
                    violations.push(format!("{rel}:{}: {}", index + 1, line.trim()));
                }
            }
        }
    }
    let _ = in_fence;
    if !violations.is_empty() {
        return Err(format!(
            "R4: nothing is deferred. None of {} may appear outside a code span.\n\n{}",
            markers.join(", "),
            violations.join("\n")
        )
        .into());
    }
    println!("audit-deferral: nothing is deferred (R4)");
    Ok(())
}

/// Diagnostic-code-shaped literals that are deliberately unregistered:
/// negative sentinels a test hands to `explain` to prove an unknown code
/// is rejected. They may appear only in test and conformance sources.
const NEGATIVE_SENTINELS: [&str; 1] = ["LLX9999"];

/// Every `LL<letter><four digits>` token in `text`.
fn code_tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|token| {
            token.len() == 7
                && token.starts_with("LL")
                && token.as_bytes()[2].is_ascii_uppercase()
                && token.as_bytes()[3..].iter().all(u8::is_ascii_digit)
        })
        .map(str::to_owned)
        .collect()
}

fn is_test_source(relative: &str) -> bool {
    relative.starts_with("crates/conformance/")
        || relative.contains("/tests/")
        || relative.starts_with("xtask/")
}

/// R5, §26.1: every diagnostic code used in Rust, tests, fixtures, or
/// documentation is registered, and every registered code is emitted
/// somewhere in the shipped sources. Rust is scanned for every
/// code-shaped literal, not only `code!(` arguments, so a code cannot be
/// smuggled through a string; the declared negative sentinels are the only
/// unregistered tokens allowed, and only in test sources.
pub fn audit_errors(root: &Path, model: &repo_model::Model) -> Result<(), Fail> {
    let registered: BTreeSet<&str> = model
        .errors
        .error
        .iter()
        .map(|row| row.code.as_str())
        .collect();
    for sentinel in NEGATIVE_SENTINELS {
        if registered.contains(sentinel) {
            return Err(format!(
                "R5: the negative sentinel `{sentinel}` must not be a registered code"
            )
            .into());
        }
    }

    // Codes constructed in Rust through the checked macro, and every other
    // code-shaped token in Rust source.
    let mut constructed: BTreeSet<String> = BTreeSet::new();
    let mut rust_files = Vec::new();
    gather(root, &["crates", "xtask"], &[".rs"], &mut rust_files);
    for path in &rust_files {
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        let relative = path
            .strip_prefix(root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let mut at = 0usize;
        while let Some(position) = text[at..].find("code!(\"") {
            let start = at + position + 7;
            if let Some(end) = text[start..].find('"') {
                constructed.insert(text[start..start + end].to_owned());
                at = start + end;
            } else {
                break;
            }
        }
        for (index, line) in text.lines().enumerate() {
            for token in code_tokens(line) {
                if registered.contains(token.as_str()) {
                    continue;
                }
                if NEGATIVE_SENTINELS.contains(&token.as_str()) {
                    if is_test_source(&relative) {
                        continue;
                    }
                    return Err(format!(
                        "R5: {relative}:{}: the negative sentinel `{token}` may appear only in test sources",
                        index + 1
                    )
                    .into());
                }
                return Err(format!(
                    "R5: {relative}:{}: `{token}` is not a registered diagnostic code (§26.1)",
                    index + 1
                )
                .into());
            }
        }
    }
    for code in &constructed {
        if !registered.contains(code.as_str()) {
            return Err(format!(
                "R5: `{code}` is constructed in Rust but not registered in model/errors.toml"
            )
            .into());
        }
    }
    let mut shipped_constructed: BTreeSet<String> = BTreeSet::new();
    let mut shipped_files = Vec::new();
    gather(root, &["crates/lexlean/src"], &[".rs"], &mut shipped_files);
    for path in &shipped_files {
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        let mut at = 0usize;
        while let Some(position) = text[at..].find("code!(\"") {
            let start = at + position + 7;
            if let Some(end) = text[start..].find('"') {
                shipped_constructed.insert(text[start..start + end].to_owned());
                at = start + end;
            } else {
                break;
            }
        }
    }
    for code in &registered {
        if !shipped_constructed.contains(*code as &str) {
            return Err(format!(
                "R5: `{code}` is registered but never constructed by the shipped crate; an unused registered code is a claim with nothing behind it (§26.1)"
            )
            .into());
        }
    }

    // Codes mentioned anywhere else must be registered too.
    let mut mention_files = Vec::new();
    gather(
        root,
        &[
            "tests",
            "features",
            "examples",
            "model",
            "spec",
            "compiler",
            "stdlib",
            "std-models",
            "std-reasoning",
            "kappa",
            "bootstrap",
        ],
        &[".toml", ".json", ".feature", ".md", ".txt", ".lex.tex"],
        &mut mention_files,
    );
    for path in mention_files {
        // SPEC.md is the normative source and states whole code *ranges*
        // (SPEC.md 26.2); range bounds are not claims this repository
        // makes, so the specification is not scanned.
        if path.file_name().is_some_and(|name| name == "SPEC.md") {
            continue;
        }
        // The chapter modules of spec/ are SPEC.md's source and state the same
        // ranges.
        if path
            .parent()
            .is_some_and(|parent| parent.ends_with("spec/src"))
            && path.file_name().is_some_and(|name| {
                let name = name.to_string_lossy();
                name.starts_with("Chapter") && name.ends_with(".lex.tex")
            })
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        // A fenced block in VERIFICATION.md is quoted gate output, not a
        // claim this repository makes: a falsifiability record shows what
        // the gate printed when its defect was planted, and a planted
        // defect is by construction an unregistered code (§27.9, and the
        // same allowance §27.10 gives fenced code in the deferral audit).
        // Everything outside the fences is still scanned.
        let quoted_output = path
            .file_name()
            .is_some_and(|name| name == "VERIFICATION.md");
        let mut fenced = false;
        for line in text.lines() {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
                continue;
            }
            if quoted_output && fenced {
                continue;
            }
            for token in code_tokens(line) {
                if !registered.contains(token.as_str()) {
                    return Err(format!(
                        "R5: `{token}` in {} is not a registered diagnostic code",
                        path.display()
                    )
                    .into());
                }
            }
        }
    }
    println!(
        "audit-errors: {} registered codes, every one constructed by the shipped crate, no unsanctioned literal in Rust, fixtures, or documentation (R5)",
        registered.len()
    );
    Ok(())
}

/// R6, §8.4: only `lexlean` ships, and no shipped crate depends on a
/// `publish = false` repository crate.
pub fn audit_shipped(root: &Path) -> Result<(), Fail> {
    let mut shipped = Vec::new();
    for entry in std::fs::read_dir(root.join("crates"))? {
        let path = entry?.path();
        let manifest = path.join("Cargo.toml");
        let Ok(text) = std::fs::read_to_string(&manifest) else {
            continue;
        };
        if !text.lines().any(|line| line.trim() == "publish = false") {
            shipped.push((
                path.file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string(),
                text,
            ));
        }
    }
    let names: Vec<&str> = shipped.iter().map(|(name, _)| name.as_str()).collect();
    if names != ["lexlean"] {
        return Err(
            format!("R6: exactly the lexlean crate ships; shipped set is {names:?}").into(),
        );
    }
    for (name, manifest) in &shipped {
        for forbidden in ["repo-model", "repo-conformance", "xtask"] {
            if manifest.contains(&format!("{forbidden} ="))
                || manifest.contains(&format!("{forbidden}.workspace"))
            {
                return Err(format!(
                    "R6: shipped crate `{name}` depends on repository-only `{forbidden}`"
                )
                .into());
            }
        }
    }
    // The shipped crate reaches the repository-root normative data through
    // in-crate links that `cargo package` dereferences (SPEC.md §7 layout,
    // §21.2 embedding, RP-12 packaging). Each link must resolve to exactly
    // the root path it stands for, so the package embeds byte-identical
    // data and no second copy can drift.
    for (link, target) in [
        ("crates/lexlean/language", "language"),
        ("crates/lexlean/schemas", "schemas"),
        ("crates/lexlean/tests/golden", "tests/golden"),
        ("crates/lexlean/model/errors.toml", "model/errors.toml"),
        ("crates/lexlean/LICENSE-APACHE", "LICENSE-APACHE"),
        ("crates/lexlean/LICENSE-MIT", "LICENSE-MIT"),
    ] {
        let link_path = root.join(link);
        let resolved = std::fs::canonicalize(&link_path).map_err(|error| {
            format!("R6: {link}: the shipped crate's normative link is missing: {error}")
        })?;
        let expected = std::fs::canonicalize(root.join(target))?;
        if resolved != expected {
            return Err(format!(
                "R6: {link} resolves to {} rather than {target}; the crate must embed the repository's own normative data",
                resolved.display()
            )
            .into());
        }
    }
    // §8.5: the dependency roles are fixed, and the SPEC names the role of
    // every dependency the shipped crate declares.
    let manifest = std::fs::read_to_string(root.join("crates/lexlean/Cargo.toml"))?;
    let spec = std::fs::read_to_string(root.join("SPEC.md"))?;
    let dependencies = dependency_roles(&manifest, &spec)?;
    println!(
        "audit-shipped: only lexlean ships, with no repository-only dependency, its {dependencies} dependencies each have a role in SPEC.md §8.5, and its normative links resolve to the repository data (R6)"
    );
    Ok(())
}

/// The names the shipped crate depends on for any target (`[dependencies]`,
/// `[build-dependencies]`, and the `[target.*]` tables of both), development
/// dependencies excepted.
fn declared_dependencies(manifest: &str) -> Result<BTreeSet<String>, Fail> {
    let data: toml::Value = manifest.parse()?;
    let mut names = BTreeSet::new();
    let mut collect = |table: Option<&toml::Value>| {
        if let Some(table) = table.and_then(toml::Value::as_table) {
            names.extend(table.keys().cloned());
        }
    };
    for kind in ["dependencies", "build-dependencies"] {
        collect(data.get(kind));
        if let Some(targets) = data.get("target").and_then(toml::Value::as_table) {
            for target in targets.values() {
                collect(target.get(kind));
            }
        }
    }
    Ok(names)
}

/// The dependencies the table of SPEC.md §8.5 gives a role.
fn specified_dependencies(spec: &str) -> BTreeSet<String> {
    let Some((_, after)) = spec.split_once("\n### 8.5 ") else {
        return BTreeSet::new();
    };
    let section = after.split("\n---\n").next().unwrap_or(after);
    section
        .lines()
        .filter_map(|line| {
            let cell = line.strip_prefix("| `")?;
            let (name, rest) = cell.split_once("` |")?;
            (!rest.trim().is_empty()).then(|| name.to_owned())
        })
        .collect()
}

/// R6, §8.5: the declared dependencies of the shipped crate and the table of
/// roles in the SPEC are the same set. Returns how many there are.
fn dependency_roles(manifest: &str, spec: &str) -> Result<usize, Fail> {
    let declared = declared_dependencies(manifest)?;
    let specified = specified_dependencies(spec);
    // Anti-vacuity: the table is read from a populated SPEC.
    if specified.is_empty() {
        return Err("R6: SPEC.md §8.5 has no table of dependency roles".into());
    }
    if let Some(name) = declared.difference(&specified).next() {
        return Err(format!(
            "R6: the shipped crate depends on `{name}`, which SPEC.md §8.5 gives no role"
        )
        .into());
    }
    if let Some(name) = specified.difference(&declared).next() {
        return Err(format!(
            "R6: SPEC.md §8.5 gives `{name}` a role, but the shipped crate does not depend on it"
        )
        .into());
    }
    Ok(declared.len())
}

/// §27.10: generated documents and schemas are current. The document halves
/// are compared by `check_model`; this audit proves every committed schema
/// is canonical JSON with the expected identity.
pub fn audit_generated(root: &Path) -> Result<(), Fail> {
    let count = audit_schema_directory(&root.join("schemas"))?;
    if count != 32 {
        return Err(format!("§7 commits exactly 32 schemas, found {count}").into());
    }
    // The schema of the compiler-tooling language (§17.20) lies outside the
    // compiler-semantics ID and is held to the same form.
    let tooling = audit_schema_directory(&root.join("tooling").join("schemas"))?;
    if tooling != 1 {
        return Err(format!("§7 commits exactly 1 tooling schema, found {tooling}").into());
    }
    println!(
        "audit-generated: {count} schemas and {tooling} tooling schema canonical and identified"
    );
    Ok(())
}

/// Every JSON file of a schema directory is canonical JSON naming its own
/// `$id`; the number of files.
fn audit_schema_directory(directory: &Path) -> Result<usize, Fail> {
    let mut count = 0usize;
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "json") {
            continue;
        }
        count += 1;
        let bytes = std::fs::read(&path)?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|error| format!("{}: {error}", path.display()))?;
        let canonical = serde_json::to_string(&sorted(value))?;
        let expected = format!("{canonical}\n");
        if bytes != expected.as_bytes() {
            return Err(format!(
                "R10: {} is not canonical JSON; regenerate the schema",
                path.display()
            )
            .into());
        }
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let identity = format!("https://github.com/UOR-Foundation/LexLean/schemas/{name}");
        if !canonical.contains(&identity) {
            return Err(format!("{}: missing its $id `{identity}`", path.display()).into());
        }
    }
    Ok(count)
}

fn sorted(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut ordered = serde_json::Map::new();
            let mut keys: Vec<String> = map.keys().cloned().collect();
            keys.sort();
            for key in keys {
                let inner = map.get(&key).cloned().unwrap_or(serde_json::Value::Null);
                ordered.insert(key, sorted(inner));
            }
            serde_json::Value::Object(ordered)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.into_iter().map(sorted).collect())
        }
        other => other,
    }
}

/// The §13.10 required semantic token IDs, exactly as the specification
/// lists them (56 IDs). Preamble options, package names, environment names,
/// and titles the fixed backend emits are additional core rows justified by
/// §13.10's second sentence and are checked through the backend source
/// rather than this list.
const REQUIRED_TOKENS: [&str; 56] = [
    "documentclass",
    "usepackage",
    "newtheorem",
    "theoremstyle",
    "begin",
    "end",
    "center",
    "large",
    "section",
    "subsection",
    "label",
    "texttt",
    "operatorname",
    "mathbb",
    "mathrm",
    "proof",
    "definition",
    "theorem",
    "lemma",
    "corollary",
    "plus",
    "minus",
    "times",
    "cdot",
    "slash",
    "equals",
    "not-equals",
    "less",
    "less-equal",
    "greater",
    "greater-equal",
    "member",
    "not-member",
    "subset",
    "subset-equal",
    "union",
    "intersection",
    "forall",
    "exists",
    "exists-unique",
    "logical-and",
    "logical-or",
    "logical-not",
    "implies",
    "iff",
    "mapsto",
    "arrow",
    "left-arrow",
    "comma",
    "period",
    "colon",
    "semicolon",
    "left-paren",
    "right-paren",
    "left-bracket",
    "right-bracket",
];

/// Every string literal in `text` (Rust source, no raw strings needed): the
/// bytes between unescaped double quotes.
fn string_literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut chars = text.chars().peekable();
    let mut in_line_comment = false;
    let mut previous = '\0';
    while let Some(c) = chars.next() {
        if in_line_comment {
            if c == '\n' {
                in_line_comment = false;
            }
            previous = c;
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            in_line_comment = true;
            previous = c;
            continue;
        }
        if c == '"' && previous != '\\' && previous != '\'' {
            let mut literal = String::new();
            let mut escaped = false;
            for inner in chars.by_ref() {
                if escaped {
                    literal.push(inner);
                    escaped = false;
                } else if inner == '\\' {
                    escaped = true;
                } else if inner == '"' {
                    break;
                } else {
                    literal.push(inner);
                }
            }
            out.push(literal);
            previous = '"';
            continue;
        }
        previous = c;
    }
    out
}

/// The literals passed directly to `sink.tok("...")`, `.tok("...")`, or
/// `tok!("...")`-style calls: the certain backend references.
fn direct_tok_literals(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut at = 0usize;
    while let Some(position) = text[at..].find(".tok(\"") {
        let start = at + position + ".tok(\"".len();
        if let Some(end) = text[start..].find('"') {
            out.insert(text[start..start + end].to_owned());
            at = start + end;
        } else {
            break;
        }
    }
    out
}

/// §13.10, §27.10: the renderer-token registry equals the minimal transitive
/// closure of tokens referenced by the fixed backend (its preamble and
/// deterministic constructs, read from the backend source) and every shipped
/// LRE, and carries every required semantic ID.
///
/// The backend's references are derived from `crates/lexlean/src/backend`:
/// every literal passed directly to `sink.tok("...")` is a certain
/// reference; `language/bootstrap.toml [backend].tokens` is the backend's
/// declared reference list, and the audit requires the two to agree in both
/// directions — every direct literal is declared, and every declared token
/// occurs as a string literal in the backend source (tokens selected through
/// a variable, such as environment names, are still literals there).
pub fn audit_language_closure(root: &Path) -> Result<(), Fail> {
    let registry_text = std::fs::read_to_string(root.join("language/renderer-tokens.toml"))?;
    let registry: toml::Value = registry_text.parse()?;
    let registry_ids: BTreeSet<String> = registry
        .get("token")
        .and_then(|tokens| tokens.as_array())
        .map(|tokens| {
            tokens
                .iter()
                .filter_map(|token| token.get("id").and_then(|id| id.as_str()))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();

    // Every language's bootstrap is read, discovered rather than listed, so a
    // newly added language cannot drift its backend tokens unseen.
    let mut bootstraps: Vec<String> = std::fs::read_dir(root.join("language"))?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with("bootstrap") && name.ends_with(".toml"))
        .map(|name| format!("language/{name}"))
        .collect();
    bootstraps.sort();
    if bootstraps.len() < 3 {
        return Err(format!(
            "R8: expected a bootstrap for every supported language, found {bootstraps:?}"
        )
        .into());
    }
    let mut declared: BTreeSet<String> = BTreeSet::new();
    for path in &bootstraps {
        let bootstrap_text = std::fs::read_to_string(root.join(path))?;
        let bootstrap: toml::Value = bootstrap_text.parse()?;
        let current: BTreeSet<String> = bootstrap
            .get("backend")
            .and_then(|backend| backend.get("tokens"))
            .and_then(|tokens| tokens.as_array())
            .map(|tokens| {
                tokens
                    .iter()
                    .filter_map(|token| token.as_str())
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        if !declared.is_empty() && declared != current {
            return Err(format!("R8: {path} declares a different fixed backend token set").into());
        }
        declared = current;
    }

    // The backend source: direct `sink.tok("...")` literals and every string
    // literal (for variable-selected tokens).
    let mut backend_files = Vec::new();
    gather(
        root,
        &["crates/lexlean/src/backend"],
        &[".rs"],
        &mut backend_files,
    );
    let mut direct: BTreeSet<String> = BTreeSet::new();
    let mut literals: BTreeSet<String> = BTreeSet::new();
    for path in backend_files
        .iter()
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
    {
        let text = std::fs::read_to_string(path)?;
        direct.extend(direct_tok_literals(&text));
        literals.extend(string_literals(&text));
    }
    if direct.is_empty() {
        return Err("R8: the backend source contains no `sink.tok(\"...\")` reference; the audit is not armed".into());
    }
    let undeclared: Vec<&String> = direct.difference(&declared).collect();
    if !undeclared.is_empty() {
        return Err(format!(
            "R8: the backend emits tokens that language/bootstrap.toml [backend].tokens does not declare: {undeclared:?}"
        )
        .into());
    }
    let stale: Vec<&String> = declared
        .iter()
        .filter(|token| !literals.contains(*token))
        .collect();
    if !stale.is_empty() {
        return Err(format!(
            "R8: language/bootstrap.toml [backend].tokens declares tokens the backend source never names: {stale:?}"
        )
        .into());
    }

    let mut referenced: BTreeSet<String> = declared;
    for entry in walkdir::WalkDir::new(root.join("language"))
        .into_iter()
        .flatten()
    {
        if !entry.file_type().is_file()
            || entry
                .path()
                .extension()
                .is_none_or(|extension| extension != "toml")
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        let mut at = 0usize;
        while let Some(position) = text[at..].find("(token ") {
            let start = at + position + 7;
            let end = text[start..]
                .find(')')
                .map(|offset| start + offset)
                .unwrap_or(text.len());
            referenced.insert(text[start..end].trim().to_owned());
            at = end;
        }
    }

    for required in REQUIRED_TOKENS {
        if !registry_ids.contains(required) {
            return Err(format!("R8: required renderer token `{required}` is missing").into());
        }
    }
    let missing: Vec<&String> = referenced.difference(&registry_ids).collect();
    if !missing.is_empty() {
        return Err(format!("R8: referenced tokens missing from the registry: {missing:?}").into());
    }
    let unused: Vec<&String> = registry_ids.difference(&referenced).collect();
    if !unused.is_empty() {
        return Err(format!(
            "R8: unused registry rows fail the language audit (§13.10): {unused:?}"
        )
        .into());
    }
    println!(
        "audit-language-closure: {} tokens, registry equals the referenced closure ({} backend, {} required) (R8)",
        registry_ids.len(),
        direct.len(),
        REQUIRED_TOKENS.len()
    );
    Ok(())
}

/// §8.1, §27.10: the shipped crate forbids unsafe Rust and the prohibition
/// is active in every shipped source file.
pub fn audit_no_unsafe(root: &Path) -> Result<(), Fail> {
    let lib = std::fs::read_to_string(root.join("crates/lexlean/src/lib.rs"))?;
    let marker = concat!("#![forbid(un", "safe_code)]");
    if !lib.contains(marker) {
        return Err("R6: crates/lexlean/src/lib.rs must carry the crate-level prohibition".into());
    }
    let needle = concat!("un", "safe ");
    let mut files = Vec::new();
    gather(root, &["crates/lexlean/src"], &[".rs"], &mut files);
    for path in files {
        if path.extension().is_none_or(|extension| extension != "rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (index, line) in text.lines().enumerate() {
            let stripped = line.split("//").next().unwrap_or("");
            if stripped.contains(needle) && !stripped.contains("forbid") {
                return Err(format!(
                    "R6: {}:{} contains an unguarded keyword the shipped crate forbids",
                    path.display(),
                    index + 1
                )
                .into());
            }
        }
    }
    println!("audit-no-unsafe: the prohibition is active (RP-09)");
    Ok(())
}

/// RP-15 (R8): a `match` that names several variants of a closed semantic
/// enum names them all, in every consumer under the compiler crate's source:
/// the Lean and LaTeX backends, validation, charge, production eligibility,
/// and the calculus with its Rust AST. A catch-all arm there would give a
/// variant added later a meaning nobody chose.
pub fn audit_classifications(root: &Path) -> Result<(), Fail> {
    use repo_model::classification;
    let base = root.join(classification::SOURCE_ROOT);
    let mut paths: Vec<PathBuf> = walkdir::WalkDir::new(&base)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file())
        .map(walkdir::DirEntry::into_path)
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    paths.sort();
    let mut sources = Vec::with_capacity(paths.len());
    for path in paths {
        let relative = path
            .strip_prefix(root)
            .map_err(|error| format!("{}: {error}", path.display()))?
            .to_string_lossy()
            .replace('\\', "/");
        sources.push((relative, std::fs::read_to_string(&path)?));
    }
    let summary = classification::audit(&sources)?;
    println!(
        "audit-classifications: {} matches naming {} or more variants of a closed enum, in {} of {} sources, are total (RP-15, R8)",
        summary.classifications(),
        classification::CLASSIFYING_ARMS,
        summary.per_file.len(),
        summary.files
    );
    Ok(())
}

/// §17.13: the production-eligibility analysis classifies every semantic
/// construct explicitly. A wildcard arm, rest pattern, implicit-default
/// binding form, or unnamed IR variant there would admit a construct to
/// production that nobody classified.
pub fn audit_production_exhaustive(root: &Path) -> Result<(), Fail> {
    let eligibility =
        std::fs::read_to_string(root.join(repo_model::exhaustive::ELIGIBILITY_SOURCE))?;
    let semantic = std::fs::read_to_string(root.join(repo_model::exhaustive::SEMANTIC_SOURCE))?;
    repo_model::exhaustive::audit_eligibility(&eligibility, &semantic)
        .map_err(|report| format!("§17.13: {report}"))?;
    for path in repo_model::exhaustive::PRESERVATION_SOURCES {
        let text = std::fs::read_to_string(root.join(path))?;
        repo_model::exhaustive::audit_preservation(path, &text, &semantic)
            .map_err(|report| format!("§17.17: {report}"))?;
    }
    let read = |path: &str| std::fs::read_to_string(root.join(path));
    use repo_model::correspondence as corr;
    let aligner = read(corr::ALIGNER_SOURCE)?;
    let rules = corr::declared_rules(&aligner).map_err(|report| format!("§17.17: {report}"))?;
    let library = lexlean::production::preserve::correspondence_rules()
        .map_err(|report| format!("§17.17 (SP-08): {report}"))?;
    corr::audit(
        &aligner,
        &library.constructors,
        &library.soundness_cases,
        &read(corr::CALCULUS_SOURCE)?,
    )
    .map_err(|report| format!("§17.17 (SP-08): {report}"))?;
    println!(
        "audit-production: every construct of {} enums has an explicit disposition (PD-07), the {} preservation sources match no construct by default, and certificate B's {} rules are exactly the correspondence's constructors, each a case of its soundness theorem, with every calculus construct named (SP-08)",
        repo_model::exhaustive::AUDITED_ENUMS.len(),
        repo_model::exhaustive::PRESERVATION_SOURCES.len(),
        rules.len()
    );
    Ok(())
}

/// The documents whose relative links and images `audit-documentation`
/// resolves: the Markdown documentation paths of the documentation route
/// (SPEC.md §9.4, `.github/ci-impact.sh`), whose pull requests run no other
/// gate that would notice a link to a file that is not there. These root
/// documents, and every Markdown file under each of `LINKED_TREES`.
pub const LINKED_DOCUMENTS: [&str; 1] = ["README.md"];

/// The images of the documentation route and the type each must keep: an
/// edit in place may change their bytes, never what they are.
pub const DOCUMENTATION_IMAGES: [(&str, &str); 2] = [
    ("assets/lexlean-logo.png", "png"),
    ("assets/lexlean-logo.svg", "svg"),
];

/// Why the image at `path` is not of `kind`, or nothing when it is: a PNG
/// begins with the eight bytes of the PNG signature; an SVG is UTF-8 text
/// with an `<svg` element and no script.
pub(crate) fn image_problem(bytes: &[u8], kind: &str) -> Option<String> {
    match kind {
        "png" => (!bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]))
            .then(|| "does not begin with the PNG signature".to_owned()),
        "svg" => match std::str::from_utf8(bytes) {
            Err(_) => Some("is not UTF-8 text".to_owned()),
            Ok(text) if !text.contains("<svg") => Some("has no <svg> element".to_owned()),
            Ok(text) if text.to_ascii_lowercase().contains("<script") => {
                Some("holds a script".to_owned())
            }
            Ok(_) => None,
        },
        other => Some(format!("has no known type `{other}`")),
    }
}

/// The directories whose Markdown files are documentation paths.
pub const LINKED_TREES: [&str; 1] = ["docs/"];

/// The linked documents of `root`: `LINKED_DOCUMENTS`, then every Markdown
/// file under `LINKED_TREES`, as Git tracks them (or, outside a checkout, as
/// they are on disk), sorted.
fn linked_documents(root: &Path, tracked: Option<&BTreeSet<String>>) -> Vec<String> {
    let mut documents: Vec<String> = LINKED_DOCUMENTS.iter().map(|d| (*d).to_owned()).collect();
    let mut under: Vec<String> = Vec::new();
    for tree in LINKED_TREES {
        match tracked {
            Some(tracked) => under.extend(
                tracked
                    .iter()
                    .filter(|path| path.starts_with(tree) && path.ends_with(".md"))
                    .cloned(),
            ),
            None => {
                for entry in walkdir::WalkDir::new(root.join(tree)).into_iter().flatten() {
                    if entry.file_type().is_file()
                        && entry.path().extension().is_some_and(|e| e == "md")
                    {
                        if let Ok(relative) = entry.path().strip_prefix(root) {
                            under.push(relative.to_string_lossy().replace('\\', "/"));
                        }
                    }
                }
            }
        }
    }
    under.sort();
    documents.extend(under);
    documents
}

/// `audit-documentation` (SPEC.md §27.10): every relative link and image of
/// each linked document names a file or directory Git tracks, inside the
/// repository, and every in-page anchor names a heading of the document.
/// Links and images in Markdown code spans and fenced code are text, not
/// links. A link resolves from the document's own directory, as Markdown
/// reads it. A README with no link is refused: the audit would read nothing
/// of it, and a README stripped of its links would pass.
pub fn audit_documentation(root: &Path) -> Result<(), Fail> {
    let mut violations = Vec::new();
    let mut checked = 0;
    let tracked = tracked_paths(root)?;
    let documents = linked_documents(root, tracked.as_ref());
    for document in &documents {
        let text = std::fs::read_to_string(root.join(document))
            .map_err(|error| format!("audit-documentation: {document}: {error}"))?;
        let (count, found) = documentation_violations_in(root, tracked.as_ref(), document, &text);
        if count == 0 && document == "README.md" {
            violations.push(format!(
                "{document}: has no link, so nothing of it is resolved"
            ));
        }
        checked += count;
        violations.extend(found);
    }
    for (image, kind) in DOCUMENTATION_IMAGES {
        match std::fs::read(root.join(image)) {
            Ok(bytes) => {
                if let Some(problem) = image_problem(&bytes, kind) {
                    violations.push(format!("{image}: {problem}"));
                }
            }
            Err(error) => violations.push(format!("{image}: {error}")),
        }
    }
    if !violations.is_empty() {
        return Err(format!(
            "audit-documentation (§9.4, §27.10):\n{}",
            violations.join("\n")
        )
        .into());
    }
    println!(
        "audit-documentation: {checked} links of {} documents resolve ({})",
        documents.len(),
        documents.join(", ")
    );
    Ok(())
}

/// The files Git tracks under `root`, and every directory that holds one, as
/// `/`-separated relative paths; nothing when `root` is no Git checkout, and
/// then the file system decides. An ignored or untracked file, such as a
/// build directory, is no target of a link in the tree others read. A
/// checkout whose index Git cannot list is refused, never read from disk.
fn tracked_paths(root: &Path) -> Result<Option<BTreeSet<String>>, Fail> {
    if !root.join(".git").exists() {
        return Ok(None);
    }
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["ls-files", "-z"])
        .output()
        .map_err(|error| format!("audit-documentation: git ls-files: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "audit-documentation: git ls-files failed in a Git checkout: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        )
        .into());
    }
    let mut paths = BTreeSet::new();
    for file in output
        .stdout
        .split(|byte| *byte == 0)
        .filter(|file| !file.is_empty())
    {
        let file = String::from_utf8_lossy(file).into_owned();
        let mut prefix = String::new();
        for component in file
            .split('/')
            .collect::<Vec<_>>()
            .split_last()
            .map_or(&[][..], |(_, dirs)| dirs)
        {
            if !prefix.is_empty() {
                prefix.push('/');
            }
            prefix.push_str(component);
            paths.insert(format!("{prefix}/"));
        }
        paths.insert(file);
    }
    Ok(Some(paths))
}

/// The number of links of `text` checked, and every violation, by line,
/// against the file system.
#[cfg(test)]
pub(crate) fn documentation_violations(
    root: &Path,
    document: &str,
    text: &str,
) -> (usize, Vec<String>) {
    documentation_violations_in(root, None, document, text)
}

/// As `documentation_violations`, against the tracked paths when given.
pub(crate) fn documentation_violations_in(
    root: &Path,
    tracked: Option<&BTreeSet<String>>,
    document: &str,
    text: &str,
) -> (usize, Vec<String>) {
    let mut anchors = BTreeSet::new();
    let mut fenced = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if !fenced && trimmed.starts_with('#') {
            let heading = trimmed.trim_start_matches('#');
            if heading.starts_with(' ') {
                anchors.insert(heading_anchor(heading.trim()));
            }
        }
    }
    let mut violations = Vec::new();
    let mut checked = 0;
    fenced = false;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        for target in link_targets(&outside_code(line)) {
            checked += 1;
            let base = document.rsplit_once('/').map_or("", |(dir, _)| dir);
            if let Some(problem) = link_problem(root, tracked, base, &target, &anchors) {
                violations.push(format!("{document}:{}: `{target}` {problem}", index + 1));
            }
        }
    }
    (checked, violations)
}

/// The line with every backtick-delimited code span blanked out.
fn outside_code(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '`' {
            out.push(c);
            continue;
        }
        let mut ticks = 1;
        while chars.peek() == Some(&'`') {
            chars.next();
            ticks += 1;
        }
        // Skip to the closing run of the same length; an unclosed span is
        // left as text, as Markdown leaves it.
        let rest: String = chars.clone().collect();
        let fence = "`".repeat(ticks);
        if let Some(end) = rest.find(&fence) {
            out.push(' ');
            // `find` gives a byte offset; the iterator steps by character,
            // so a span holding `λ` would otherwise swallow what follows it.
            for _ in 0..rest[..end].chars().count() + ticks {
                chars.next();
            }
        } else {
            out.push_str(&fence);
        }
    }
    out
}

/// The targets of the inline links and images (`[text](target "title")`),
/// the reference definitions (`[label]: target`), and the `src` and `href`
/// attributes of the line.
fn link_targets(line: &str) -> Vec<String> {
    let mut targets = Vec::new();
    let bytes = line.as_bytes();
    let mut index = 0;
    while let Some(offset) = line[index..].find("](") {
        let start = index + offset + 2;
        let mut depth = 0usize;
        let mut end = start;
        while end < bytes.len() {
            match bytes[end] {
                b'(' => depth += 1,
                b')' if depth == 0 => break,
                b')' => depth -= 1,
                _ => {}
            }
            end += 1;
        }
        let inner = line[start..end].trim();
        let inner = inner.strip_prefix('<').map_or(inner, |rest| {
            rest.split_once('>').map_or(rest, |(target, _)| target)
        });
        if let Some(target) = inner.split_whitespace().next() {
            targets.push(target.to_owned());
        }
        index = end.min(line.len());
        if index >= line.len() {
            break;
        }
    }
    let trimmed = line.trim_start();
    if trimmed.starts_with('[') {
        if let Some((label, rest)) = trimmed.split_once("]:") {
            if !label.contains(']') {
                if let Some(target) = rest.split_whitespace().next() {
                    targets.push(target.trim_matches(['<', '>']).to_owned());
                }
            }
        }
    }
    for attribute in ["src=\"", "href=\""] {
        let mut rest = line;
        while let Some(offset) = rest.find(attribute) {
            rest = &rest[offset + attribute.len()..];
            if let Some(end) = rest.find('"') {
                targets.push(rest[..end].to_owned());
                rest = &rest[end..];
            }
        }
    }
    targets
}

/// GitHub's anchor of a heading: lowercase, punctuation but `-` and `_`
/// dropped, each space a `-`.
fn heading_anchor(heading: &str) -> String {
    heading
        .to_lowercase()
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
            _ => None,
        })
        .collect()
}

/// Why `target` does not resolve, or nothing when it does.
fn link_problem(
    root: &Path,
    tracked: Option<&BTreeSet<String>>,
    base: &str,
    target: &str,
    anchors: &BTreeSet<String>,
) -> Option<String> {
    let is_scheme = target.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty()
            && scheme
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic())
            && scheme
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    });
    if is_scheme || target.starts_with("//") {
        return None;
    }
    if let Some(anchor) = target.strip_prefix('#') {
        return (!anchors.contains(anchor)).then(|| "names no heading of the document".to_owned());
    }
    let path = target.split(['#', '?']).next().unwrap_or_default();
    if path.is_empty() {
        return Some("is empty".to_owned());
    }
    if path.starts_with('/') || path.starts_with('\\') {
        return Some("is absolute; a relative link names a path inside the repository".to_owned());
    }
    let Some(relative) = percent_decoded(path) else {
        return Some("has a malformed percent escape".to_owned());
    };
    // From the document's directory: `../x` in `docs/a.md` is `x`.
    let decoded = if base.is_empty() {
        relative
    } else {
        format!("{base}/{relative}")
    };
    let mut depth = 0i32;
    for component in decoded.split('/') {
        match component {
            "" | "." => {}
            ".." => {
                depth -= 1;
                if depth < 0 {
                    return Some("leaves the repository".to_owned());
                }
            }
            _ => depth += 1,
        }
    }
    if let Some(tracked) = tracked {
        let normal: Vec<&str> = decoded
            .split('/')
            .filter(|component| !component.is_empty() && *component != ".")
            .collect();
        let mut stack: Vec<&str> = Vec::new();
        for component in normal {
            if component == ".." {
                stack.pop();
            } else {
                stack.push(component);
            }
        }
        let joined = stack.join("/");
        if decoded.ends_with('/') {
            return (!tracked.contains(&format!("{joined}/")))
                .then(|| "names no directory Git tracks".to_owned());
        }
        return (!tracked.contains(&joined) && !tracked.contains(&format!("{joined}/")))
            .then(|| "names no file Git tracks".to_owned());
    }
    let resolved = root.join(decoded.trim_end_matches('/'));
    if decoded.ends_with('/') {
        if !resolved.is_dir() {
            return Some("names no directory of the repository".to_owned());
        }
    } else if !resolved.exists() {
        return Some("names no file of the repository".to_owned());
    }
    None
}

/// `path` with each `%XX` escape decoded, or nothing when an escape is bad.
fn percent_decoded(path: &str) -> Option<String> {
    let bytes = path.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let hex = path.get(index + 1..index + 3)?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).ok()
}
