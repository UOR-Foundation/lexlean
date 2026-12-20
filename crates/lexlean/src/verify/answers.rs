//! One answer for every claim of a checked project (SPEC.md §20.6).
//!
//! A verification ends in one outcome for the whole project. This module says
//! what that outcome establishes of each theorem the author wrote, and it does
//! so from what the run left behind ([`Evidence`]), never from silence:
//! [`Answer::Uncertain`] is the answer of every claim for which nothing better
//! was established. `proved` needs the claim's own row in the published
//! attestation, `refuted` a verified negation (§22.14), and `not attested` a
//! Lean that is known to have read the whole module and to have said nothing
//! against the claim or anything it depends on.
//!
//! Nothing here starts a process or reads a file, and no diagnostic changes.

use std::collections::{BTreeMap, BTreeSet};

use crate::artifact::declaration_id::Key;
use crate::code;
use crate::diagnostic::Diagnostic;
use crate::error::LexLeanError;
use crate::ir::core::CoreDeclKind;
use crate::ir::semantic::SemanticDeclaration;
use crate::link::CheckedProject;
use crate::verify::refute::Verdicts;

/// A half-open byte range of a module's normalized source.
pub type Range = (usize, usize);

/// What a verification establishes of a claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Answer {
    /// The published attestation has a row for it.
    Proved,
    /// Its negation is verified (§22.14).
    Refuted,
    /// Neither: nothing better was established.
    Uncertain,
    /// Lean said nothing against it, but nothing attests it.
    NotAttested,
    /// The run gave no account of its module.
    NotChecked,
}

impl Answer {
    /// Every answer.
    pub const ALL: [Self; 5] = [
        Self::Proved,
        Self::Refuted,
        Self::Uncertain,
        Self::NotAttested,
        Self::NotChecked,
    ];

    /// The answer's word in the command result (§20.6).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proved => "proved",
            Self::Refuted => "refuted",
            Self::Uncertain => "uncertain",
            Self::NotAttested => "not attested",
            Self::NotChecked => "not checked",
        }
    }

    /// The answer a word names.
    #[must_use]
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|answer| answer.as_str() == word)
    }
}

/// One claim with its answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimAnswer {
    /// The module that states the claim.
    pub module: String,
    /// The claim's name in that module.
    pub claim: String,
    /// What was established of it.
    pub answer: Answer,
    /// Why, in one sentence.
    pub reason: String,
}

/// What kind of module a declaration stands in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Layer {
    /// A document module: its declarations have places, and no graph.
    Document,
    /// A native core module: its declarations have neither.
    Core,
    /// A semantic module: its declarations have both.
    Semantic,
}

/// A declaration, with its place when it has one.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Declared {
    key: Key,
    layer: Layer,
    theorem: bool,
    range: Option<Range>,
}

/// The declarations of a checked project, with the theorems among them.
///
/// Taken right after the check: rendering and verification release the places
/// this reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Claims {
    declared: Vec<Declared>,
}

impl Claims {
    /// The declarations of `checked`, by module and then in source order.
    #[must_use]
    pub fn of(checked: &CheckedProject) -> Self {
        let mut declared = Vec::new();
        for (name, module) in &checked.modules {
            let document = &module.document;
            for declaration in document.declarations() {
                declared.push(Declared {
                    key: (name.clone(), declaration.lean_name.clone()),
                    layer: Layer::Document,
                    theorem: declaration.kind.is_theorem_like(),
                    range: module
                        .decl_origins
                        .get(&declaration.component)
                        .map(|origin| origin.whole),
                });
            }
            if let Some(core) = &document.core {
                for declaration in &core.declarations {
                    declared.push(Declared {
                        key: (name.clone(), declaration.name.clone()),
                        layer: Layer::Core,
                        theorem: matches!(declaration.kind, CoreDeclKind::Theorem),
                        range: None,
                    });
                }
            }
            if let Some(semantic) = &document.semantic {
                // Places that do not match the declarations one for one are
                // no places.
                let ranges = crate::verify::refute::declaration_ranges(&module.normalized)
                    .filter(|ranges| ranges.len() == semantic.declarations.len());
                for (index, declaration) in semantic.declarations.iter().enumerate() {
                    declared.push(Declared {
                        key: (name.clone(), declaration.name().to_owned()),
                        layer: Layer::Semantic,
                        theorem: matches!(declaration, SemanticDeclaration::Theorem { .. }),
                        range: ranges.as_ref().map(|ranges| ranges[index]),
                    });
                }
            }
        }
        Self { declared }
    }

    /// The declarations of the stopped module one of Lean's messages lies in.
    #[must_use]
    pub fn refused(&self, evidence: &Evidence) -> BTreeSet<Key> {
        Messages::of(self, evidence)
            .owners
            .into_iter()
            .cloned()
            .collect()
    }

    /// The semantic theorems of `module`: the claims whose dependencies can
    /// be told one by one.
    #[must_use]
    pub fn semantic_theorems(&self, module: &str) -> Vec<Key> {
        self.declared
            .iter()
            .filter(|declared| {
                declared.theorem && declared.layer == Layer::Semantic && declared.key.0 == module
            })
            .map(|declared| declared.key.clone())
            .collect()
    }
}

/// How the elaboration of the module the run stopped at ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// Lean gave no result, for a reason that is the machine's: it could not
    /// be started or waited for, or a file could not be written.
    NoResult,
    /// Lean answered with messages. `clean` when it is known to have read the
    /// module to its end ([`ended_cleanly`]).
    Rejected {
        /// Did Lean end in its ordinary way?
        clean: bool,
    },
    /// Anything else, a limit among them.
    Unfinished,
}

impl Stop {
    /// How an elaboration that gave no record ended, from its diagnostic.
    #[must_use]
    pub fn of(diagnostic: &Diagnostic) -> Self {
        let machine = [
            code!("LLV7001"),
            code!("LLV7018"),
            code!("LLB6003"),
            code!("LLI9001"),
        ];
        if machine.contains(&diagnostic.code) {
            Self::NoResult
        } else {
            Self::Unfinished
        }
    }
}

/// What a verification run left behind, also when it failed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Evidence {
    /// The Lean module of each module of the project.
    pub lean_modules: BTreeMap<String, String>,
    /// The runtime modules each module's generated text imports.
    pub runtime_uses: BTreeMap<String, BTreeSet<String>>,
    /// The modules Lean accepted without a word.
    pub accepted: BTreeSet<String>,
    /// The module whose elaboration stopped the run, and how.
    pub stopped: Option<(String, Stop)>,
    /// Lean's messages on that module, by place; `None` for one with no place.
    pub messages: Vec<Option<Range>>,
    /// The Lean modules the replay did not pass.
    pub replay_refused: BTreeSet<String>,
    /// Did the axiom audit fail?
    pub audit_failed: bool,
    /// The full Lean names whose axiom policy was violated (`LLV7005`).
    pub refused_axioms: BTreeSet<String>,
    /// The full Lean names the published attestation has a row for; `None`
    /// when nothing was published.
    pub attested: Option<BTreeSet<String>>,
    /// Why no refutation was tried in the whole run, when one might have been.
    pub unrefuted: Option<String>,
    /// The failure that ended the run, as code and message.
    pub cause: String,
}

impl Evidence {
    /// Record that Lean answered with messages on `module`.
    pub fn rejected(&mut self, module: &str, clean: bool, diagnostics: &[Diagnostic]) {
        self.stopped = Some((module.to_owned(), Stop::Rejected { clean }));
        self.messages = diagnostics
            .iter()
            .map(|diagnostic| {
                diagnostic
                    .primary
                    .as_ref()
                    .map(|span| (span.byte_start, span.byte_end))
            })
            .collect();
    }
}

/// The failure that ended a run, in one line.
#[must_use]
pub fn cause(error: &LexLeanError) -> String {
    error.diagnostics.first().map_or_else(
        || format!("{} failure", error.class.as_str()),
        |diagnostic| {
            let line = diagnostic.message.lines().next().unwrap_or_default();
            format!("{}: {line}", diagnostic.code.as_str())
        },
    )
}

/// Lean 4.32.2 ends a file after this many errors (`maxErrors`).
const MAX_ERRORS: usize = 100;

/// What Lean, or the system under it, writes when it dies or gives up. Text
/// that stands under no message of its own is joined to the message above it,
/// so it is looked for in the raw output. One of these inside a real message
/// costs an `uncertain` and no more.
const DEATHS: [&str; 5] = [
    "PANIC",
    "tack overflow",
    "out of memory",
    "uncaught exception",
    "maximum number of errors",
];

/// Did a Lean that rejected a module read it to its end? Only then does its
/// silence about a declaration say anything. Judged on the raw output: the
/// ordinary exit code of a rejection, nothing on stderr, nothing before the
/// first located message, no death, and fewer errors than Lean stops at.
#[must_use]
pub fn ended_cleanly(exit_code: i32, stdout: &str, stderr: &str) -> bool {
    let errors = crate::verify::parse_lean_messages(stdout)
        .iter()
        .filter(|message| message.severity == "error")
        .count();
    exit_code == 1
        && stderr.trim().is_empty()
        && crate::verify::lean_output_preamble(stdout).is_empty()
        && errors > 0
        && errors < MAX_ERRORS
        && !DEATHS.iter().any(|death| stdout.contains(death))
}

/// What the claims of a project depend on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Relations {
    /// Each module with itself and all it imports, directly or through others.
    pub imports: BTreeMap<String, BTreeSet<String>>,
    /// Which of the declarations Lean refused ([`Claims::refused`]) a semantic
    /// theorem of the stopped module depends on, itself included. A claim that
    /// is missing here is taken to depend on every declaration of its module.
    pub needs: BTreeMap<Key, BTreeSet<Key>>,
}

/// Do two ranges share a byte? An empty range stands for the byte it is at.
fn overlap(left: Range, right: Range) -> bool {
    left.0 < right.1.max(right.0 + 1) && right.0 < left.1.max(left.0 + 1)
}

/// Lean's messages on the stopped module, by declaration.
struct Messages<'a> {
    /// The declarations a message lies in.
    owners: BTreeSet<&'a Key>,
    /// Does every message lie wholly inside one declaration?
    placed: bool,
}

impl<'a> Messages<'a> {
    fn of(claims: &'a Claims, evidence: &Evidence) -> Self {
        let mut owners = BTreeSet::new();
        let mut placed = true;
        let declared: Vec<&Declared> = claims
            .declared
            .iter()
            .filter(|declared| {
                evidence
                    .stopped
                    .as_ref()
                    .is_some_and(|(module, _)| declared.key.0 == *module)
            })
            .collect();
        for message in &evidence.messages {
            let mut inside = false;
            for declared in &declared {
                match (*message, declared.range) {
                    (Some(message), Some(range)) if overlap(message, range) => {
                        owners.insert(&declared.key);
                        inside |= range.0 <= message.0 && message.1 <= range.1;
                    }
                    // A declaration without a place may own any message of
                    // its module.
                    (_, None) => {
                        owners.insert(&declared.key);
                    }
                    _ => {}
                }
            }
            placed &= inside;
        }
        Self { owners, placed }
    }
}

/// The answer of every claim of `claims`, in their order, from what the run
/// left behind: the rules of SPEC.md §20.6, the first that holds.
#[must_use]
pub fn answers(
    claims: &Claims,
    relations: &Relations,
    evidence: &Evidence,
    verdicts: &Verdicts,
) -> Vec<ClaimAnswer> {
    let messages = Messages::of(claims, evidence);
    claims
        .declared
        .iter()
        .filter(|declared| declared.theorem)
        .map(|declared| {
            let (answer, reason) = from_publication(declared, evidence)
                .or_else(|| from_refutation(declared, evidence, verdicts, &messages))
                .or_else(|| from_module(declared, relations, evidence, &messages))
                .or_else(|| from_later_stages(declared, relations, evidence))
                .unwrap_or_else(|| from_silence(declared, evidence, &messages));
            ClaimAnswer {
                module: declared.key.0.clone(),
                claim: declared.key.1.clone(),
                answer,
                reason,
            }
        })
        .collect()
}

/// An answer with its reason.
type Reasoned = (Answer, String);

/// The full Lean name a declaration is audited and attested under.
fn full_name(declared: &Declared, evidence: &Evidence) -> String {
    let (module, name) = &declared.key;
    match evidence.lean_modules.get(module) {
        Some(lean) if declared.layer != Layer::Core => format!("{lean}.{name}"),
        _ => name.clone(),
    }
}

/// Something was published: the claim has a row in it or has not.
fn from_publication(declared: &Declared, evidence: &Evidence) -> Option<Reasoned> {
    let attested = evidence.attested.as_ref()?;
    Some(if attested.contains(&full_name(declared, evidence)) {
        (
            Answer::Proved,
            "the published attestation has a row for it".to_owned(),
        )
    } else {
        (
            Answer::Uncertain,
            "the published attestation has no row for it: it was not audited".to_owned(),
        )
    })
}

/// The claim's negation is verified, or Lean has a message on the claim.
fn from_refutation(
    declared: &Declared,
    evidence: &Evidence,
    verdicts: &Verdicts,
    messages: &Messages<'_>,
) -> Option<Reasoned> {
    let verdict = verdicts.get(&declared.key);
    if let Some(Ok(refutation)) = verdict {
        let reason = format!(
            "its negation is verified (refutation attestation {})",
            refutation.attestation
        );
        return Some((Answer::Refuted, reason));
    }
    if !messages.owners.contains(&declared.key) {
        return None;
    }
    if declared.range.is_none() {
        let reason =
            "Lean did not accept its module, and which declaration it refused cannot be told"
                .to_owned();
        return Some((Answer::Uncertain, reason));
    }
    let why = match (verdict, &evidence.unrefuted) {
        // Lean's messages run over several lines; a reason is one (§20.6).
        (Some(Err(reason)), _) => format!(
            "its negation did not verify: {}",
            reason.lines().next().unwrap_or_default()
        ),
        (_, Some(reason)) => reason.clone(),
        _ => "only a closed claim proved by `decide` that Lean rejects can be refuted".to_owned(),
    };
    Some((
        Answer::Uncertain,
        format!("Lean did not accept it, which does not make it false; {why}"),
    ))
}

/// Lean gave no account of the claim's module, or refused something in it
/// that the claim depends on.
fn from_module(
    declared: &Declared,
    relations: &Relations,
    evidence: &Evidence,
    messages: &Messages<'_>,
) -> Option<Reasoned> {
    let module = &declared.key.0;
    let cause = &evidence.cause;
    if evidence.accepted.contains(module) {
        return None;
    }
    match &evidence.stopped {
        Some((stopped, Stop::NoResult)) if stopped == module => Some((
            Answer::NotChecked,
            format!("Lean gave no result on its module: {cause}"),
        )),
        Some((stopped, _)) if stopped == module => {
            blocked_by(declared, relations, messages).map(|reason| (Answer::Uncertain, reason))
        }
        _ => Some((
            Answer::NotChecked,
            format!("the run ended before its module was checked: {cause}"),
        )),
    }
}

/// The replay, the audit, or the axiom policy refused the claim or what it
/// rests on, or the run failed after Lean accepted the claim's module.
fn from_later_stages(
    declared: &Declared,
    relations: &Relations,
    evidence: &Evidence,
) -> Option<Reasoned> {
    let module = &declared.key.0;
    let cause = &evidence.cause;
    if let Some(refused) = replay_refused(module, relations, evidence) {
        return Some((
            Answer::Uncertain,
            format!("the replay did not pass `{refused}`, which it rests on: {cause}"),
        ));
    }
    if evidence.audit_failed {
        return Some((
            Answer::Uncertain,
            format!("the axiom audit failed: {cause}"),
        ));
    }
    if evidence
        .refused_axioms
        .contains(&full_name(declared, evidence))
    {
        return Some((
            Answer::NotAttested,
            "Lean accepted it, and its axiom policy refuses it (LLV7005)".to_owned(),
        ));
    }
    evidence.accepted.contains(module).then(|| {
        (
            Answer::NotAttested,
            format!("Lean accepted it, but the project has no attestation: {cause}"),
        )
    })
}

/// Lean said nothing of the claim. That counts only when Lean read the module
/// to its end and every message it gave has its place.
fn from_silence(declared: &Declared, evidence: &Evidence, messages: &Messages<'_>) -> Reasoned {
    let read_to_its_end = matches!(evidence.stopped, Some((_, Stop::Rejected { clean: true })));
    if read_to_its_end
        && messages.placed
        && declared.layer == Layer::Semantic
        && declared.range.is_some()
    {
        return (
            Answer::NotAttested,
            "Lean reported nothing against it, but the project has no attestation".to_owned(),
        );
    }
    (
        Answer::Uncertain,
        format!("Lean is not known to have read it: {}", evidence.cause),
    )
}

/// The declaration a claim depends on that one of Lean's messages lies in.
fn blocked_by(
    declared: &Declared,
    relations: &Relations,
    messages: &Messages<'_>,
) -> Option<String> {
    let Some(needed) = relations.needs.get(&declared.key) else {
        return messages.owners.first().map(|(module, name)| {
            format!("Lean did not accept `{name}` of `{module}`, and whether it depends on that cannot be told")
        });
    };
    messages
        .owners
        .iter()
        .find(|owner| needed.contains(**owner))
        .map(|(_, name)| format!("it depends on `{name}`, which Lean did not accept"))
}

/// The module a claim of `module` rests on that the replay did not pass: its
/// own, one it imports, or a runtime module one of them uses.
fn replay_refused(module: &str, relations: &Relations, evidence: &Evidence) -> Option<String> {
    let own = BTreeSet::from([module.to_owned()]);
    relations
        .imports
        .get(module)
        .unwrap_or(&own)
        .iter()
        .flat_map(|import| {
            let runtime = evidence.runtime_uses.get(import).into_iter().flatten();
            evidence.lean_modules.get(import).into_iter().chain(runtime)
        })
        .find(|name| evidence.replay_refused.contains(*name))
        .cloned()
}

#[cfg(test)]
#[path = "answers_tests.rs"]
mod tests;
