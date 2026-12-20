//! The rules of [`super::answers`], each over evidence made up for it. The
//! same rules over real projects and the pinned Lean are VR-24's
//! (`claim_answers` of the conformance suite).

use super::*;
use crate::verify::refute::Refutation;

const CAUSE: &str = "LLV7002: the cause";

fn key(module: &str, name: &str) -> Key {
    (module.to_owned(), name.to_owned())
}

fn names(names: &[&str]) -> BTreeSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn declared(module: &str, name: &str, layer: Layer, range: Option<Range>) -> Declared {
    Declared {
        key: key(module, name),
        layer,
        theorem: !name.starts_with("def_"),
        range,
    }
}

/// `Base` holds one claim. `Main`, which imports it, holds a helper
/// definition and three claims, of which `uses` depends on `first` and on the
/// helper, and `alone` on nothing. `Other` imports neither.
fn claims() -> Claims {
    Claims {
        declared: vec![
            declared("Base", "ground", Layer::Semantic, Some((0, 10))),
            declared("Main", "def_helper", Layer::Semantic, Some((0, 10))),
            declared("Main", "first", Layer::Semantic, Some((10, 20))),
            declared("Main", "uses", Layer::Semantic, Some((20, 30))),
            declared("Main", "alone", Layer::Semantic, Some((30, 40))),
            declared("Other", "apart", Layer::Semantic, Some((0, 10))),
        ],
    }
}

fn relations() -> Relations {
    let need = |names: &[&str]| names.iter().map(|name| key("Main", name)).collect();
    Relations {
        imports: BTreeMap::from([
            ("Base".to_owned(), names(&["Base"])),
            ("Main".to_owned(), names(&["Base", "Main"])),
            ("Other".to_owned(), names(&["Other"])),
        ]),
        needs: BTreeMap::from([
            (key("Main", "first"), need(&["first"])),
            (key("Main", "uses"), need(&["uses", "first", "def_helper"])),
            (key("Main", "alone"), need(&["alone"])),
        ]),
    }
}

/// A run in which Lean accepted `accepted` and nothing else is known.
fn accepting(accepted: &[&str]) -> Evidence {
    Evidence {
        lean_modules: ["Base", "Main", "Other"]
            .into_iter()
            .map(|module| (module.to_owned(), format!("L.{module}")))
            .collect(),
        accepted: names(accepted),
        cause: CAUSE.to_owned(),
        ..Evidence::default()
    }
}

/// A run that `Main` stopped, with Lean's messages at `messages`.
fn stopping(stop: Stop, messages: &[Option<Range>]) -> Evidence {
    Evidence {
        stopped: Some(("Main".to_owned(), stop)),
        messages: messages.to_vec(),
        ..accepting(&["Base"])
    }
}

const CLEAN: Stop = Stop::Rejected { clean: true };

fn all(evidence: &Evidence, verdicts: &Verdicts) -> Vec<(String, Answer)> {
    answers(&claims(), &relations(), evidence, verdicts)
        .into_iter()
        .map(|answer| (format!("{}.{}", answer.module, answer.claim), answer.answer))
        .collect()
}

/// The answers in the order of `claims`: `ground`, `first`, `uses`, `alone`,
/// `apart`. That order and that each claim is there once are checked too.
fn words(evidence: &Evidence, verdicts: &Verdicts) -> [Answer; 5] {
    let found = all(evidence, verdicts);
    let order: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        order,
        [
            "Base.ground",
            "Main.first",
            "Main.uses",
            "Main.alone",
            "Other.apart"
        ]
    );
    [0, 1, 2, 3, 4].map(|index: usize| found[index].1)
}

fn reason_of(evidence: &Evidence, verdicts: &Verdicts, claim: &str) -> String {
    answers(&claims(), &relations(), evidence, verdicts)
        .into_iter()
        .find(|answer| answer.claim == claim)
        .expect("the claim has an answer")
        .reason
}

fn refuted(claim: &str) -> Verdicts {
    Verdicts::from([(
        key("Main", claim),
        Ok(Refutation {
            statement: "¬(p)".to_owned(),
            attestation: "ab12".to_owned(),
            root: ".lexlean/refutations/ab12".to_owned(),
            axioms: Vec::new(),
        }),
    )])
}

use Answer::{NotAttested, NotChecked, Proved, Refuted, Uncertain};

#[test]
fn every_answer_has_one_word_and_every_word_one_answer() {
    for answer in Answer::ALL {
        assert_eq!(Answer::of_word(answer.as_str()), Some(answer));
    }
    let words = [
        "proved",
        "refuted",
        "uncertain",
        "not attested",
        "not checked",
    ];
    assert_eq!(Answer::ALL.map(Answer::as_str), words);
    for other in ["", "Proved", "undecided", "accepted"] {
        assert_eq!(Answer::of_word(other), None);
    }
}

#[test]
fn a_row_in_the_published_attestation_is_a_proof_and_its_absence_is_not() {
    let mut evidence = accepting(&["Base", "Main", "Other"]);
    evidence.attested = Some(names(&["L.Base.ground", "L.Main.first", "L.Other.apart"]));
    // `uses` and `alone` were published without a row.
    assert_eq!(
        words(&evidence, &Verdicts::new()),
        [Proved, Proved, Uncertain, Uncertain, Proved]
    );
    // A row of another module's claim of the same name is not this claim's.
    evidence.attested = Some(names(&["L.Other.ground", "ground"]));
    assert_eq!(words(&evidence, &Verdicts::new()), [Uncertain; 5]);
}

#[test]
fn without_evidence_nothing_is_checked() {
    assert_eq!(
        words(&Evidence::default(), &Verdicts::new()),
        [NotChecked; 5]
    );
    assert_eq!(
        words(&accepting(&[]), &Verdicts::new()),
        [NotChecked; 5],
        "the run ended before Lean"
    );
    assert!(reason_of(&accepting(&[]), &Verdicts::new(), "apart").contains(CAUSE));
}

#[test]
fn a_true_claim_beside_a_refuted_one_is_not_attested() {
    let evidence = stopping(CLEAN, &[Some((12, 14))]);
    assert_eq!(
        words(&evidence, &refuted("first")),
        // `uses` depends on the refuted claim; `Other` was never reached.
        [NotAttested, Refuted, Uncertain, NotAttested, NotChecked]
    );
    assert!(reason_of(&evidence, &refuted("first"), "first").contains("ab12"));
    assert!(reason_of(&evidence, &refuted("first"), "uses").contains("`first`"));
}

#[test]
fn a_rejected_claim_is_uncertain_with_its_reason() {
    let evidence = stopping(CLEAN, &[Some((32, 35))]);
    assert_eq!(
        words(&evidence, &Verdicts::new()),
        [NotAttested, NotAttested, NotAttested, Uncertain, NotChecked]
    );
    let alone = |evidence: &Evidence, verdicts: &Verdicts| reason_of(evidence, verdicts, "alone");
    assert!(alone(&evidence, &Verdicts::new()).contains("only a closed claim"));
    let tried = Verdicts::from([(key("Main", "alone"), Err("LLS8002: a limit".to_owned()))]);
    assert!(alone(&evidence, &tried).contains("its negation did not verify: LLS8002"));
    // Lean's message runs over several lines; the reason is the first.
    let long = Verdicts::from([(key("Main", "alone"), Err("LLV7002: one\n  two".to_owned()))]);
    assert!(alone(&evidence, &long).ends_with("LLV7002: one"));
    let mut whole = evidence;
    whole.unrefuted = Some("the sources changed".to_owned());
    assert!(alone(&whole, &Verdicts::new()).contains("the sources changed"));
}

#[test]
fn a_message_in_a_definition_reaches_every_claim_that_uses_it() {
    let evidence = stopping(CLEAN, &[Some((3, 4))]);
    assert_eq!(
        words(&evidence, &Verdicts::new()),
        [NotAttested, NotAttested, Uncertain, NotAttested, NotChecked]
    );
    // Without the relations, whatever is silent may depend on it.
    let mut blind = relations();
    blind.needs.clear();
    let answers = answers(&claims(), &blind, &evidence, &Verdicts::new());
    let main: Vec<Answer> = answers
        .iter()
        .filter(|answer| answer.module == "Main")
        .map(|answer| answer.answer)
        .collect();
    assert_eq!(main, [Uncertain; 3]);
}

/// The declarations a claim's dependencies are looked for among: each a
/// message lies in, and each without a place.
#[test]
fn what_lean_refused_is_told_by_its_messages() {
    let refused = |messages: &[Option<Range>]| claims().refused(&stopping(CLEAN, messages));
    assert_eq!(
        refused(&[Some((3, 4)), Some((12, 14))]),
        BTreeSet::from([key("Main", "def_helper"), key("Main", "first")])
    );
    assert!(refused(&[]).is_empty());
    assert!(claims().refused(&accepting(&["Base"])).is_empty());
}

#[test]
fn silence_counts_only_when_lean_read_the_whole_module() {
    let silent = |evidence: &Evidence| words(evidence, &Verdicts::new())[3];
    assert_eq!(silent(&stopping(CLEAN, &[Some((12, 14))])), NotAttested);
    // Lean died, or it is not known how it ended.
    let died = Stop::Rejected { clean: false };
    assert_eq!(silent(&stopping(died, &[Some((12, 14))])), Uncertain);
    assert_eq!(silent(&stopping(Stop::Unfinished, &[])), Uncertain);
    // A message has no place, stands between declarations, or spans two.
    for message in [None, Some((45, 46)), Some((15, 25)), Some((0, 100))] {
        assert_eq!(
            silent(&stopping(CLEAN, &[Some((12, 14)), message])),
            Uncertain,
            "{message:?}"
        );
    }
}

#[test]
fn a_machine_that_gave_no_result_checked_nothing() {
    assert_eq!(
        words(&stopping(Stop::NoResult, &[]), &Verdicts::new()),
        [NotAttested, NotChecked, NotChecked, NotChecked, NotChecked]
    );
    for (code, stop) in [
        (code!("LLV7001"), Stop::NoResult),
        (code!("LLV7018"), Stop::NoResult),
        (code!("LLB6003"), Stop::NoResult),
        (code!("LLS8002"), Stop::Unfinished),
        (code!("LLV7002"), Stop::Unfinished),
    ] {
        assert_eq!(Stop::of(&Diagnostic::new(code, "a failure")), stop);
    }
}

#[test]
fn a_refused_replay_reaches_every_module_above_it() {
    let mut evidence = accepting(&["Base", "Main", "Other"]);
    evidence.replay_refused = names(&["L.Base"]);
    assert_eq!(
        words(&evidence, &Verdicts::new()),
        [Uncertain, Uncertain, Uncertain, Uncertain, NotAttested]
    );
    // The same for a runtime module that `Base` uses.
    evidence.replay_refused = names(&["Runtime.List"]);
    evidence
        .runtime_uses
        .insert("Base".to_owned(), names(&["Runtime.List"]));
    assert_eq!(
        words(&evidence, &Verdicts::new()),
        [Uncertain, Uncertain, Uncertain, Uncertain, NotAttested]
    );
}

#[test]
fn a_failed_audit_leaves_every_claim_uncertain() {
    let mut evidence = accepting(&["Base", "Main", "Other"]);
    evidence.audit_failed = true;
    assert_eq!(words(&evidence, &Verdicts::new()), [Uncertain; 5]);
}

#[test]
fn an_axiom_policy_refuses_a_claim_that_lean_accepted() {
    let mut evidence = accepting(&["Base", "Main", "Other"]);
    // A refused definition does not make the claims that use it uncertain.
    evidence.refused_axioms = names(&["L.Main.first", "L.Main.def_helper"]);
    assert_eq!(words(&evidence, &Verdicts::new()), [NotAttested; 5]);
    let reason = |claim| reason_of(&evidence, &Verdicts::new(), claim);
    assert!(reason("first").contains("LLV7005"));
    assert!(reason("uses").contains("Lean accepted it, but"));
    assert!(reason("ground").contains(CAUSE));
}

#[test]
fn a_claim_without_a_place_or_a_graph_is_never_taken_to_be_accepted() {
    for (layer, range) in [
        (Layer::Core, None),
        (Layer::Semantic, None),
        (Layer::Document, Some((10, 20))),
    ] {
        let claims = Claims {
            declared: vec![
                declared("Main", "silent", layer, range),
                declared("Main", "rejected", Layer::Semantic, Some((20, 30))),
            ],
        };
        let evidence = stopping(CLEAN, &[Some((22, 24))]);
        let found = answers(&claims, &Relations::default(), &evidence, &Verdicts::new());
        assert_eq!(found[0].answer, Uncertain, "{layer:?}");
        // Accepted and then published, it is proved like any other.
        let mut published = accepting(&["Main"]);
        published.attested = Some(names(&["L.Main.silent", "silent"]));
        let found = answers(&claims, &Relations::default(), &published, &Verdicts::new());
        assert_eq!(found[0].answer, Proved, "{layer:?}");
    }
}

#[test]
fn an_empty_place_is_the_byte_it_is_at() {
    assert!(overlap((5, 5), (0, 10)));
    assert!(overlap((0, 10), (9, 9)));
    assert!(!overlap((10, 10), (0, 10)));
    assert!(!overlap((0, 10), (10, 20)));
}

#[test]
fn only_an_ordinary_rejection_ends_cleanly() {
    let error = "a.lean:3:4: error: it is false\n  goal\n";
    assert!(ended_cleanly(1, error, ""));
    assert!(ended_cleanly(1, &error.repeat(99), "\n"));
    let dead = [
        (134, error.to_owned(), ""),
        (-1, error.to_owned(), ""),
        (0, error.to_owned(), ""),
        (1, error.to_owned(), "lake: something"),
        (1, String::new(), ""),
        (1, "a.lean:3:4: warning: unused\n".to_owned(), ""),
        (1, format!("a stray line\n{error}"), ""),
        (1, error.repeat(100), ""),
        (1, format!("{error}INTERNAL PANIC: unreachable\n"), ""),
        (1, format!("{error}Stack overflow detected. Aborting.\n"), ""),
        (1, format!("{error}out of memory\n"), ""),
        (1, format!("{error}uncaught exception: no file\n"), ""),
        (
            1,
            "a.lean:3:4: error: maximum number of errors (100; from option `maxErrors`) reached, exiting\n"
                .to_owned(),
            "",
        ),
    ];
    for (exit_code, stdout, stderr) in dead {
        assert!(
            !ended_cleanly(exit_code, &stdout, stderr),
            "{exit_code} {stdout} {stderr}"
        );
    }
}
