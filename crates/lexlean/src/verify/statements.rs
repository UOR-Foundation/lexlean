//! The statement blocks of a verification (SPEC.md §22.15).
//!
//! A verification settles some claims: it proves them, refutes them, or leaves
//! them uncertain. Each settled claim is written as one
//! [`crate::artifact::statement_block`], with the blocks of the model it is
//! stated in. A claim the run did not settle has no block: no block means
//! "not judged", never "uncertain".
//!
//! The blocks are written on this computer and nowhere else. They repeat what
//! the attestation and the diagnostics say, so no failure to write them
//! changes what `verify` answers.

use std::collections::{BTreeMap, BTreeSet};

use camino::Utf8Path;

use crate::api::RenderedBuild;
use crate::artifact::canonical_json::Json;
use crate::artifact::content_id::{tree_kappa, Kappa};
use crate::artifact::declaration_id::declaration_ids;
use crate::artifact::statement_block::{
    chain, Block, File, Link, Model, Module, Proof, Refusal, Refutation, Statement, Subject,
    Unresolved, Verdict,
};
use crate::config::LexiconSource;
use crate::diagnostic::Diagnostic;
use crate::ir::semantic::{SemanticDeclaration, SemanticModule};
use crate::link::CheckedProject;
use crate::lock::Lock;
use crate::project::Project;
use crate::verify::refute::{self, Claim, Verdicts};

/// The schema tag of `index.json`, which names each settled claim's block.
pub const INDEX_SPEC: &str = "lexlean/statements/1";

/// Why a run that settled no claim has no statement blocks.
pub const NOTHING_SETTLED: &str = "the run settled no claim";

/// What a run settled of one claim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled {
    /// Lean verified it.
    Proved {
        /// The ID of the attestation that says so.
        attestation: Kappa,
        /// The axioms that attestation records.
        axioms: Vec<String>,
    },
    /// A refutation run verified its negation.
    Refuted(refute::Refutation),
    /// Neither it nor its negation is verified.
    Uncertain(Unresolved),
}

/// Every claim a run settled.
pub type Outcome = BTreeMap<Claim, Settled>;

/// Why a project has no statement blocks at all, when it has none.
#[must_use]
pub fn refusal(project: &Project, lock: &Lock) -> Option<String> {
    let language = &project.config.language;
    if language != crate::LANGUAGE_1_2 {
        return Some(format!(
            "the project is in language {language}; move it to language 1.2"
        ));
    }
    lock.source_packages.first().map(|package| {
        format!(
            "the project uses the source package `{}`, which a model block cannot hold yet",
            package.id
        )
    })
}

/// The semantic theorems of a project: the claims a block can state.
fn theorems(checked: &CheckedProject) -> Vec<Claim> {
    let mut found = Vec::new();
    for (module, checked_module) in &checked.modules {
        if let Some(semantic) = &checked_module.document.semantic {
            for declaration in &semantic.declarations {
                if matches!(declaration, SemanticDeclaration::Theorem { .. }) {
                    found.push((module.clone(), declaration.name().to_owned()));
                }
            }
        }
    }
    found
}

/// The full Lean name of a claim.
fn full_name(checked: &CheckedProject, claim: &Claim) -> String {
    format!(
        "{}.{}",
        checked.modules[&claim.0].document.lean_module, claim.1
    )
}

/// What a whole verification settled: every theorem is proved, with the axioms
/// its attestation in `root` records.
///
/// # Errors
///
/// That the attestation cannot be read, or the theorem it has no row for.
pub fn proved(
    checked: &CheckedProject,
    attestation: Kappa,
    root: &Utf8Path,
) -> Result<Outcome, String> {
    let observed =
        refute::observed_axioms(root).ok_or_else(|| "the attestation cannot be read".to_owned())?;
    theorems(checked)
        .into_iter()
        .map(|claim| {
            let name = full_name(checked, &claim);
            let axioms = observed
                .get(&name)
                .cloned()
                .ok_or_else(|| format!("the attestation has no row for `{name}`"))?;
            Ok((
                claim,
                Settled::Proved {
                    attestation,
                    axioms,
                },
            ))
        })
        .collect()
}

/// What a failed verification settled: the claims a refutation run refuted,
/// and those whose own proof Lean rejected, which are uncertain. A claim that
/// depends on a declaration Lean rejected is not settled, and neither is a
/// claim Lean accepted, since a failed verification attests nothing.
///
/// # Errors
///
/// Why the project's dependencies cannot be read.
pub fn unproved(
    checked: &CheckedProject,
    build: &RenderedBuild,
    diagnostics: &[Diagnostic],
    verdicts: &Verdicts,
) -> Result<Outcome, String> {
    let claims = refute::rejected(checked, build, diagnostics);
    let blocked: BTreeSet<Claim> = refute::blocked(checked, build, &claims, diagnostics)
        .map_err(|diagnostic| diagnostic.message)?
        .into_iter()
        .map(|(claim, _)| claim)
        .collect();
    Ok(claims
        .into_iter()
        .filter(|claim| !blocked.contains(claim))
        .map(|claim| {
            let settled = match verdicts.get(&claim) {
                Some(Ok(refutation)) => Settled::Refuted(refutation.clone()),
                _ => Settled::Uncertain(Unresolved::Rejected),
            };
            (claim, settled)
        })
        .collect())
}

/// The blocks of one run, each once, by the digest that addresses it.
#[derive(Default)]
struct Blocks(BTreeMap<String, Vec<u8>>);

impl Blocks {
    fn add(&mut self, block: Block) -> Link {
        let digest = Kappa::of(&block.bytes).hex().to_owned();
        self.0.insert(digest, block.bytes);
        block.link
    }

    /// The chain of `bytes`, named by its first block.
    fn file(&mut self, bytes: &[u8]) -> Link {
        let blocks = chain(bytes);
        let first = blocks[0].link;
        for block in blocks {
            self.add(block);
        }
        first
    }
}

/// What a run writes: its blocks, each by the digest that names its file, and
/// the index of the claims it settled.
pub struct Files {
    blocks: BTreeMap<String, Vec<u8>>,
    index: Vec<u8>,
}

/// The project-relative directory the blocks and the index go to.
#[must_use]
pub fn directory(project: &Project) -> String {
    format!("{}/statements", project.config.build_root)
}

fn index_path(project: &Project) -> String {
    format!("{}/index.json", directory(project))
}

/// May there be an index of an earlier run? One that cannot be looked at
/// counts, so that [`clear`] gives the reason it stays.
#[must_use]
pub fn indexed(project: &Project) -> bool {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    match std::fs::symlink_metadata(project.absolute(&index_path(project)).as_std_path()) {
        Ok(_) => true,
        Err(io_error) => !matches!(io_error.kind(), NotFound | NotADirectory),
    }
}

/// Remove the index of an earlier run, so that none of its verdicts looks
/// current. Its blocks stay: each is true of the model it names. The caller
/// holds the project's mutation lock.
///
/// # Errors
///
/// Why the index is still there.
pub fn clear(project: &Project) -> Result<(), String> {
    if !indexed(project) {
        return Ok(());
    }
    let path = index_path(project);
    let kept = |reason: String| format!("the index of an earlier run cannot be removed: {reason}");
    let absolute = project
        .confined_creatable(&path)
        .map_err(|diagnostic| kept(diagnostic.message))?;
    std::fs::remove_file(absolute.as_std_path())
        .map_err(|io_error| kept(format!("{path}: {io_error}")))
}

/// Write every block that is not there yet, and then, in one move, the index.
/// A block that is there is kept once its bytes are the ones its name says.
/// The caller holds the project's mutation lock.
///
/// # Errors
///
/// Why the index is not written.
pub fn write(project: &Project, files: &Files) -> Result<(), String> {
    let directory = directory(project);
    let blocks = format!("{directory}/blocks");
    let root = project
        .confined_creatable(&blocks)
        .map_err(|diagnostic| diagnostic.message)?;
    std::fs::create_dir_all(root.as_std_path())
        .map_err(|io_error| format!("{blocks}: {io_error}"))?;
    let staging = project
        .confined_dir(&directory)
        .map_err(|diagnostic| diagnostic.message)?;
    for (digest, bytes) in &files.blocks {
        let path = format!("{blocks}/{digest}.block");
        let absolute = project
            .confined_creatable(&path)
            .map_err(|diagnostic| diagnostic.message)?;
        match std::fs::read(absolute.as_std_path()) {
            Ok(found) if found == *bytes => {}
            Ok(_) => {
                return Err(format!(
                    "{path} does not hold the block it is named by; refusing to overwrite it"
                ));
            }
            Err(io_error) if io_error.kind() == std::io::ErrorKind::NotFound => {
                place(&staging, &absolute, bytes)
                    .map_err(|io_error| format!("{path}: {io_error}"))?;
            }
            Err(io_error) => return Err(format!("{path}: {io_error}")),
        }
    }
    crate::artifact::fsync_dir(root.as_std_path());
    let path = index_path(project);
    let absolute = project
        .confined_creatable(&path)
        .map_err(|diagnostic| diagnostic.message)?;
    place(&staging, &absolute, &files.index).map_err(|io_error| format!("{path}: {io_error}"))?;
    crate::artifact::fsync_dir(staging.as_std_path());
    Ok(())
}

/// Write `bytes` to a file of its own in `staging`, and move it to `target`.
fn place(staging: &Utf8Path, target: &Utf8Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut file = tempfile::Builder::new()
        .prefix(".staging-")
        .tempfile_in(staging.as_std_path())?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist(target.as_std_path())
        .map_err(|persist_error| persist_error.error)?;
    Ok(())
}

/// The blocks of every claim the run settled, and the index that names them.
///
/// # Errors
///
/// Why none is written: the block that cannot be made, or the file that is no
/// longer what the run read.
pub fn files(
    project: &Project,
    lock: &Lock,
    checked: &CheckedProject,
    outcome: &Outcome,
) -> Result<Files, String> {
    let mut blocks = Blocks::default();
    let mut sources = Sources::of(project, lock, checked, &mut blocks)?;
    let ids = statement_ids(project, checked);
    let mut texts: BTreeMap<&str, BTreeMap<String, String>> = BTreeMap::new();
    let mut rows = Vec::new();
    for (claim, settled) in outcome {
        let (module, theorem) = claim;
        let name = full_name(checked, claim);
        let refused = |reason: Refusal| format!("`{name}`: {reason}");
        let text = texts
            .entry(module)
            .or_insert_with(|| {
                crate::backend::semantic::claims(
                    &checked.modules[module],
                    &project.config.module_prefix,
                )
            })
            .get(theorem)
            .cloned()
            .ok_or_else(|| format!("`{name}` has no statement"))?;
        let statement_id = *ids
            .get(claim)
            .ok_or_else(|| format!("`{name}` has no statement ID"))?;
        let (model, model_name) = sources.model(checked, module, &mut blocks)?;
        let statement = |subject, claim, verdict, axioms| Statement {
            subject,
            model,
            verifier: format!("lexlean-{}", crate::COMPILER_VERSION),
            deps: Vec::new(),
            claim,
            verdict,
            axioms,
        };
        let (state, verdict, axioms) = match settled {
            Settled::Proved {
                attestation,
                axioms,
            } => ("proved", proof(*attestation), axioms.clone()),
            Settled::Refuted(refutation) => {
                let attestation = Kappa::parse(&format!("blake3:{}", refutation.attestation))?;
                let negation = statement(
                    Subject::Negation { of: statement_id },
                    refutation.statement.clone(),
                    proof(attestation),
                    refutation.axioms.clone(),
                );
                blocks.add(negation.block().map_err(refused)?);
                let refutation = Refutation::by(&negation).map_err(refused)?;
                ("refuted", Verdict::Refuted(refutation), Vec::new())
            }
            Settled::Uncertain(reason) => ("uncertain", Verdict::Uncertain(*reason), Vec::new()),
        };
        let subject = Subject::Claim {
            name: name.clone(),
            statement_id,
        };
        let block = statement(subject, text, verdict, axioms)
            .block()
            .map_err(refused)?;
        rows.push(Json::object(vec![
            ("name", Json::Str(name.clone())),
            ("verdict", Json::Str(state.to_owned())),
            ("block", Json::Str(Kappa::of(&block.bytes).label())),
            ("model", Json::Str(model_name.label())),
        ]));
        blocks.add(block);
    }
    let index = Json::object(vec![
        ("spec", Json::Str(INDEX_SPEC.to_owned())),
        ("semantic_id", Json::Str(checked.semantic_id.label())),
        ("statements", Json::Arr(rows)),
    ]);
    Ok(Files {
        blocks: blocks.0,
        index: index.to_file_bytes(),
    })
}

fn proof(attestation: Kappa) -> Verdict {
    Verdict::Proved(Proof {
        lexlean_label: attestation,
        legacy_sha256: None,
    })
}

/// The statement ID of every semantic theorem (§21.9).
fn statement_ids(project: &Project, checked: &CheckedProject) -> BTreeMap<Claim, Kappa> {
    let language = &project.config.language;
    let semantic: Vec<(&str, &SemanticModule)> = checked
        .modules
        .iter()
        .filter_map(|(name, module)| Some((name.as_str(), module.document.semantic.as_ref()?)))
        .collect();
    let compiler = crate::compiler_semantics_id_for(language);
    let mut found = BTreeMap::new();
    for (module, rows) in declaration_ids(compiler, language, &semantic) {
        for row in rows {
            if let Some(id) = row.statement_id {
                found.insert((module.clone(), row.name), id);
            }
        }
    }
    found
}

/// The parts of the run's model blocks, and the models already made, by the
/// module whose claims they are for.
struct Sources {
    project: Link,
    lock: Link,
    files: Vec<File>,
    models: BTreeMap<String, (Link, Kappa)>,
}

impl Sources {
    /// The files every model of the project links: the Lake workspace's pinned
    /// files, the model artifacts, and the glossaries kept in the project.
    /// Each is read again and held to the digest the run checked it by.
    fn of(
        project: &Project,
        lock: &Lock,
        checked: &CheckedProject,
        blocks: &mut Blocks,
    ) -> Result<Self, String> {
        let message = |diagnostic: Diagnostic| diagnostic.message;
        let changed = |path: &str| format!("{path} changed during the run");
        let pinned = lock
            .workspace_files
            .iter()
            .map(|(path, kappa)| (path, *kappa))
            .chain(
                project
                    .config
                    .artifact_sources
                    .iter()
                    .map(|source| (&source.path, source.kappa)),
            );
        let mut found: Vec<(String, Vec<u8>)> = Vec::new();
        for (path, expected) in pinned {
            let absolute = project.confined_file(path).map_err(message)?;
            let bytes = std::fs::read(absolute.as_std_path())
                .map_err(|io_error| format!("{path}: {io_error}"))?;
            if Kappa::of(&bytes) != expected {
                return Err(changed(path));
            }
            found.push((path.clone(), bytes));
        }
        for source in &project.config.lexicon_sources {
            let LexiconSource::Path { package, path } = source else {
                continue;
            };
            let root = project.confined_dir(path).map_err(message)?;
            let entries = crate::lock::collect_package_files(&root, path).map_err(|found| {
                let found: Vec<String> = found.into_iter().map(message).collect();
                found.join("; ")
            })?;
            let borrowed: Vec<(&str, &[u8])> = entries
                .iter()
                .map(|(entry, bytes)| (entry.as_str(), bytes.as_slice()))
                .collect();
            let locked = lock.packages.iter().find(|row| row.id == *package);
            if locked.map(|row| row.tree_kappa) != Some(tree_kappa(&borrowed)) {
                return Err(changed(path));
            }
            for (entry, bytes) in entries {
                found.push((format!("{path}/{entry}"), bytes));
            }
        }
        Ok(Self {
            project: blocks.file(project.config.canonical_toml().as_bytes()),
            lock: blocks.file(&checked.canonical_lock),
            files: found
                .into_iter()
                .map(|(path, bytes)| File {
                    path,
                    source: blocks.file(&bytes),
                })
                .collect(),
            models: BTreeMap::new(),
        })
    }

    /// The model the claims of `module` are stated in: the modules it imports,
    /// directly or through others, and itself, each as the normalized source
    /// the source ID is made from (§21.3). Its link, and the name of its block.
    fn model(
        &mut self,
        checked: &CheckedProject,
        module: &str,
        blocks: &mut Blocks,
    ) -> Result<(Link, Kappa), String> {
        if let Some(made) = self.models.get(module) {
            return Ok(*made);
        }
        let model = Model {
            project: self.project,
            lock: self.lock,
            modules: refute::imported(checked, [module])
                .into_iter()
                .map(|name| {
                    let source = &checked.modules[&name];
                    Module {
                        path: source.document.source_path.clone(),
                        source: blocks.file(source.normalized.as_bytes()),
                        name,
                    }
                })
                .collect(),
            files: self.files.clone(),
            lexlean_label: checked.semantic_id,
        };
        let block = model
            .block()
            .map_err(|reason| format!("the model of `{module}`: {reason}"))?;
        let name = Kappa::of(&block.bytes);
        let made = (blocks.add(block), name);
        self.models.insert(module.to_owned(), made);
        Ok(made)
    }
}
