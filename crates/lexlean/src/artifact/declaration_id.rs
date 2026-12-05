//! Declaration IDs (SPEC.md §21.9): a content address for every declaration
//! of a language-1.2 semantic module, and for every theorem's statement.
//!
//! A declaration's ID covers its canonical JSON and the IDs of the project
//! declarations it references, so the IDs form a hash chain: changing one
//! declaration changes its ID and the IDs of the declarations that reach it by
//! reference, and nothing else. Declarations that reference one another are
//! one strongly connected group and are hashed together.
//!
//! The IDs are computed in two passes a module at a time, in module order:
//! [`prepare_module`] writes each declaration as the text that is hashed and
//! finds what it references, and [`hash_module`] hashes the texts over the IDs
//! of the modules before it. A declaration references only its own module and
//! modules its module imports, which come before it, and a group never spans
//! two modules, since imports are acyclic, so a module at a time gives the
//! IDs of the whole project at once. `build` and a kept `serve` both compute
//! them through [`ModuleDeclarations::update`]; `serve` keeps each module's
//! prepared texts and rows and uses them again while what they were computed
//! over holds (§23.4).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::artifact::canonical_json::Json;
use crate::artifact::content_id::{FramedHasher, Kappa};
use crate::ir::semantic::{SemanticDeclaration, SemanticModule};

/// The schema tag of a published declarations file.
pub const DECLARATIONS_SPEC: &str = "lexlean/declarations/2";

/// A project declaration: its module and its name.
pub type Key = (String, String);

/// One declaration's identity, in source order within its module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationRow {
    /// The declaration's name.
    pub name: String,
    /// The declaration's kind (`definition`, `theorem`, ...).
    pub kind: &'static str,
    /// The declaration ID (§21.9).
    pub id: Kappa,
    /// For a theorem, the ID of its statement without its proof.
    pub statement_id: Option<Kappa>,
    /// The label of the declaration alone, without the body of a definition
    /// or the proof of a theorem, and over no reference's ID: it changes
    /// only when what another declaration can read of this one's own text
    /// does. It is not part of the published file (§21.9); a kept `serve`
    /// reads it (§23.4).
    pub signature_id: Kappa,
    /// The project declarations it references: `None` for its own module.
    pub references: Vec<(Option<String>, String)>,
}

/// The fixed inputs every recipe frames first.
struct Context<'a> {
    compiler_semantics: Kappa,
    language: &'a str,
}

impl Context<'_> {
    fn hasher(&self, domain: &str) -> FramedHasher {
        let mut hasher = FramedHasher::new(domain);
        hasher.frame_kappa("compiler-semantics", self.compiler_semantics);
        hasher.frame("language", self.language.as_bytes());
        hasher.frame("toolchain", crate::LEAN_TOOLCHAIN.as_bytes());
        hasher
    }
}

/// A declaration as hashed: its canonical JSON with references to its own
/// module written without `module`, as text, and the project declarations
/// it references; for a theorem, the same of its statement without its
/// proof; and the text of its signature.
#[derive(Debug, Clone)]
pub struct PreparedDeclaration {
    name: String,
    kind: &'static str,
    text: String,
    references: BTreeSet<Key>,
    statement: Option<(String, BTreeSet<Key>)>,
    signature: String,
}

/// The prepared declarations of one module, in source order, with every
/// question asked of the modules before it while they were prepared: which
/// names they declare. The texts are the module's while the module is the
/// same and every answer is.
#[derive(Debug, Clone, Default)]
pub struct PreparedModule {
    declarations: Vec<PreparedDeclaration>,
    asked: BTreeMap<Key, bool>,
}

impl PreparedModule {
    /// Whether every question asked of the modules before it has the same
    /// answer from `declared`.
    #[must_use]
    pub fn still_holds(&self, declared: &dyn Fn(&Key) -> bool) -> bool {
        self.asked
            .iter()
            .all(|(key, found)| declared(key) == *found)
    }
}

/// What the declaration IDs of one module are computed from and give: its
/// prepared texts, its rows, and the ID of each declaration of another
/// module the rows were hashed over.
#[derive(Debug, Clone, Default)]
pub struct ModuleDeclarations {
    prepared: Option<PreparedModule>,
    rows: Vec<DeclarationRow>,
    external: BTreeMap<Key, Kappa>,
}

impl ModuleDeclarations {
    /// The rows, in source order.
    #[must_use]
    pub fn rows(&self) -> &[DeclarationRow] {
        &self.rows
    }

    /// Bring the rows of `module` up to date. `declared` names every
    /// declaration of the modules before it, and `earlier` holds their IDs.
    /// When `same_module` (the module is the one these were computed from,
    /// a kept `serve` taking it from its kept check), the prepared texts are
    /// used again while every question they asked has the same answer, and
    /// the rows while also every ID they were hashed over is the same; any
    /// other time both are computed. The rows are what [`declaration_ids`]
    /// gives the module over the whole project.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        compiler_semantics: Kappa,
        language: &str,
        module: &str,
        semantic: &SemanticModule,
        same_module: bool,
        declared: &dyn Fn(&Key) -> bool,
        earlier: &BTreeMap<Key, Kappa>,
    ) {
        let prepared_holds = same_module
            && self
                .prepared
                .as_ref()
                .is_some_and(|prepared| prepared.still_holds(declared));
        if !prepared_holds {
            self.prepared = Some(prepare_module(module, semantic, declared));
        }
        let rows_hold = prepared_holds
            && !self.rows.is_empty()
            && self
                .external
                .iter()
                .all(|(key, id)| earlier.get(key) == Some(id));
        if rows_hold {
            return;
        }
        let Some(prepared) = &self.prepared else {
            return;
        };
        self.rows = hash_module(compiler_semantics, language, module, prepared, earlier);
        self.external = prepared
            .declarations
            .iter()
            .flat_map(|declaration| {
                let statement = declaration
                    .statement
                    .iter()
                    .flat_map(|(_, references)| references);
                declaration.references.iter().chain(statement)
            })
            .filter(|key| key.0 != module)
            .filter_map(|key| Some((key.clone(), *earlier.get(key)?)))
            .collect();
    }
}

/// Write each declaration of `module` as the text that is hashed. A
/// reference names a project declaration when it names one of `module`'s
/// own or one `declared` names, a declaration of a module before it.
///
/// # Panics
///
/// Never on a linked module: declarations serialize to canonical JSON.
#[must_use]
pub fn prepare_module(
    module: &str,
    semantic: &SemanticModule,
    declared: &dyn Fn(&Key) -> bool,
) -> PreparedModule {
    let own: BTreeSet<&str> = semantic
        .declarations
        .iter()
        .map(SemanticDeclaration::name)
        .collect();
    let asked: RefCell<BTreeMap<Key, bool>> = RefCell::new(BTreeMap::new());
    let declarations = {
        let known = |key: &Key| {
            if key.0 == module {
                return own.contains(key.1.as_str());
            }
            let found = declared(key);
            asked.borrow_mut().insert(key.clone(), found);
            found
        };
        semantic
            .declarations
            .iter()
            .map(|declaration| prepare(module, declaration, &known))
            .collect()
    };
    PreparedModule {
        declarations,
        asked: asked.into_inner(),
    }
}

/// The rows of `module` in source order, from its prepared declarations and
/// the IDs of the declarations of the modules before it, `earlier`.
#[must_use]
pub fn hash_module(
    compiler_semantics: Kappa,
    language: &str,
    module: &str,
    prepared: &PreparedModule,
    earlier: &BTreeMap<Key, Kappa>,
) -> Vec<DeclarationRow> {
    let context = Context {
        compiler_semantics,
        language,
    };
    let by_key: BTreeMap<Key, &PreparedDeclaration> = prepared
        .declarations
        .iter()
        .map(|declaration| ((module.to_owned(), declaration.name.clone()), declaration))
        .collect();
    let ids = hash_groups_over(&context, &by_key, earlier);
    prepared
        .declarations
        .iter()
        .map(|declaration| row(&context, module, declaration, &ids, earlier))
        .collect()
}

/// Every declaration ID of the semantic modules of a project, by module, each
/// module's rows in source order, computed over the whole project at once.
/// `build` and `serve` compute them a module at a time
/// ([`ModuleDeclarations::update`]); this is the definition they are held to.
///
/// # Panics
///
/// Never on a linked project: declarations serialize to canonical JSON.
#[must_use]
pub fn declaration_ids(
    compiler_semantics: Kappa,
    language: &str,
    modules: &[(&str, &SemanticModule)],
) -> BTreeMap<String, Vec<DeclarationRow>> {
    let context = Context {
        compiler_semantics,
        language,
    };
    let known: BTreeSet<Key> = modules
        .iter()
        .flat_map(|(module, semantic)| {
            semantic
                .declarations
                .iter()
                .map(|declaration| ((*module).to_owned(), declaration.name().to_owned()))
        })
        .collect();
    let is_known = |key: &Key| known.contains(key);
    let prepared: Vec<(&str, Vec<PreparedDeclaration>)> = modules
        .iter()
        .map(|(module, semantic)| {
            (
                *module,
                semantic
                    .declarations
                    .iter()
                    .map(|declaration| prepare(module, declaration, &is_known))
                    .collect(),
            )
        })
        .collect();
    let by_key: BTreeMap<Key, &PreparedDeclaration> = prepared
        .iter()
        .flat_map(|(module, declarations)| {
            declarations.iter().map(|declaration| {
                (
                    ((*module).to_owned(), declaration.name.clone()),
                    declaration,
                )
            })
        })
        .collect();
    let ids = hash_groups_over(&context, &by_key, &BTreeMap::new());
    prepared
        .iter()
        .map(|(module, declarations)| {
            (
                (*module).to_owned(),
                declarations
                    .iter()
                    .map(|declaration| row(&context, module, declaration, &ids, &BTreeMap::new()))
                    .collect(),
            )
        })
        .collect()
}

/// One declaration's row, its ID and those of what it references in `ids`
/// or, for a declaration of an earlier module, in `earlier`.
fn row(
    context: &Context<'_>,
    module: &str,
    declaration: &PreparedDeclaration,
    ids: &BTreeMap<Key, Kappa>,
    earlier: &BTreeMap<Key, Kappa>,
) -> DeclarationRow {
    let id_of = |key: &Key| ids.get(key).or_else(|| earlier.get(key)).copied();
    DeclarationRow {
        name: declaration.name.clone(),
        kind: declaration.kind,
        id: id_of(&(module.to_owned(), declaration.name.clone()))
            .expect("every declaration has an ID"),
        statement_id: declaration.statement.as_ref().map(|(text, references)| {
            let mut hasher = context.hasher("lexlean-statement-v2");
            hasher.frame("statement", text.as_bytes());
            frame_references(&mut hasher, module, references, &id_of);
            hasher.finish()
        }),
        signature_id: {
            let mut hasher = context.hasher("lexlean-signature-v1");
            hasher.frame("declaration", declaration.signature.as_bytes());
            hasher.finish()
        },
        references: declaration
            .references
            .iter()
            .map(|(target, name)| ((target != module).then(|| target.clone()), name.clone()))
            .collect(),
    }
}

/// The canonical JSON of one declaration's rows, the published file (§21.9).
#[must_use]
pub fn declarations_json(module: &str, rows: &[DeclarationRow]) -> Json {
    Json::object(vec![
        ("spec", Json::Str(DECLARATIONS_SPEC.to_owned())),
        ("module", Json::Str(module.to_owned())),
        (
            "declarations",
            Json::Arr(
                rows.iter()
                    .map(|row| {
                        let mut fields = vec![
                            ("name", Json::Str(row.name.clone())),
                            ("kind", Json::Str(row.kind.to_owned())),
                            ("id", Json::Str(row.id.label())),
                            (
                                "references",
                                Json::Arr(
                                    row.references
                                        .iter()
                                        .map(|(module, name)| {
                                            let mut reference =
                                                vec![("name", Json::Str(name.clone()))];
                                            if let Some(module) = module {
                                                reference
                                                    .push(("module", Json::Str(module.clone())));
                                            }
                                            Json::object(reference)
                                        })
                                        .collect(),
                                ),
                            ),
                        ];
                        if let Some(statement) = row.statement_id {
                            fields.push(("statement_id", Json::Str(statement.label())));
                        }
                        Json::object(fields)
                    })
                    .collect(),
            ),
        ),
    ])
}

/// One declaration as hashed. This is the one place a declaration is written
/// as text for its ID.
fn prepare(
    module: &str,
    declaration: &SemanticDeclaration,
    known: &dyn Fn(&Key) -> bool,
) -> PreparedDeclaration {
    // As deep as the linker admitted it (`max_scope_depth`), past the bounded
    // reader's 128 levels.
    let raw = Json::parse_unbounded(
        &serde_json::to_vec(declaration).expect("a declaration serializes to canonical JSON"),
    )
    .expect("a declaration uses canonical JSON values");
    let mut references = BTreeSet::new();
    let json = normalize(module, raw, known, &mut references);
    let own = (module.to_owned(), declaration.name().to_owned());
    references.remove(&own);
    let without = |left_out: &str| match &json {
        Json::Obj(fields) => Json::Obj(
            fields
                .iter()
                .filter(|(name, _)| name.as_str() != left_out)
                .map(|(name, value)| (name.clone(), value.clone()))
                .collect(),
        ),
        other => other.clone(),
    };
    let statement = matches!(declaration, SemanticDeclaration::Theorem { .. }).then(|| {
        let without_proof = without("proof");
        let mut statement_references = BTreeSet::new();
        collect(module, &without_proof, known, &mut statement_references);
        statement_references.remove(&own);
        (without_proof.to_canonical_string(), statement_references)
    });
    let signature = match declaration {
        SemanticDeclaration::Definition { .. } => without("body").to_canonical_string(),
        SemanticDeclaration::Theorem { .. } => statement.as_ref().map_or_else(
            || without("proof").to_canonical_string(),
            |(text, _)| text.clone(),
        ),
        _ => json.to_canonical_string(),
    };
    PreparedDeclaration {
        name: declaration.name().to_owned(),
        kind: declaration.kind(),
        text: json.to_canonical_string(),
        references,
        statement,
        signature,
    }
}

/// A member reference is an object whose keys are exactly `name`, or `module`
/// and `name`, with string values (§17.12).
fn member_reference(fields: &BTreeMap<String, Json>) -> Option<(Option<&str>, &str)> {
    let Some(Json::Str(name)) = fields.get("name") else {
        return None;
    };
    match (fields.len(), fields.get("module")) {
        (1, None) => Some((None, name)),
        (2, Some(Json::Str(module))) => Some((Some(module), name)),
        _ => None,
    }
}

/// The project declaration a member reference depends on: the declaration it
/// names, or, for a member the compiler generates for a declaration (a
/// constructor or a field, named `Owner.member`), its owner.
fn resolve(
    module: &str,
    target: Option<&str>,
    name: &str,
    known: &dyn Fn(&Key) -> bool,
) -> Option<Key> {
    let target = target.unwrap_or(module);
    let mut candidate = name;
    loop {
        let key = (target.to_owned(), candidate.to_owned());
        if known(&key) {
            return Some(key);
        }
        candidate = &candidate[..candidate.rfind('.')?];
    }
}

/// Write references to the own module without `module`, and record every
/// reference that names a project declaration.
fn normalize(
    module: &str,
    value: Json,
    known: &dyn Fn(&Key) -> bool,
    references: &mut BTreeSet<Key>,
) -> Json {
    match value {
        Json::Obj(fields) => {
            if let Some((target, name)) = member_reference(&fields) {
                if let Some(key) = resolve(module, target, name, known) {
                    let own = key.0 == module;
                    references.insert(key);
                    if own {
                        let mut local = BTreeMap::new();
                        local.insert("name".to_owned(), fields["name"].clone());
                        return Json::Obj(local);
                    }
                }
                return Json::Obj(fields);
            }
            Json::Obj(
                fields
                    .into_iter()
                    .map(|(key, value)| (key, normalize(module, value, known, references)))
                    .collect(),
            )
        }
        Json::Arr(items) => Json::Arr(
            items
                .into_iter()
                .map(|item| normalize(module, item, known, references))
                .collect(),
        ),
        other => other,
    }
}

/// The project declarations a normalized value references.
fn collect(
    module: &str,
    value: &Json,
    known: &dyn Fn(&Key) -> bool,
    references: &mut BTreeSet<Key>,
) {
    match value {
        Json::Obj(fields) => {
            if let Some((target, name)) = member_reference(fields) {
                if let Some(key) = resolve(module, target, name, known) {
                    references.insert(key);
                }
                return;
            }
            for value in fields.values() {
                collect(module, value, known, references);
            }
        }
        Json::Arr(items) => {
            for item in items {
                collect(module, item, known, references);
            }
        }
        _ => {}
    }
}

/// Frame each reference, by `(module, name)`: its name, its module when it is
/// another module's, and its declaration ID.
fn frame_references(
    hasher: &mut FramedHasher,
    module: &str,
    references: &BTreeSet<Key>,
    id_of: &dyn Fn(&Key) -> Option<Kappa>,
) {
    for key in references {
        if key.0 != module {
            hasher.frame("reference-module", key.0.as_bytes());
        }
        hasher.frame("reference", key.1.as_bytes());
        hasher.frame_kappa(
            "reference-id",
            id_of(key).expect("a referenced declaration is hashed before"),
        );
    }
}

/// Hash every strongly connected group of the reference graph of
/// `prepared`, referenced groups first, and return the ID of each of its
/// declarations. A reference that leaves `prepared` names a declaration of an
/// earlier module, whose ID `earlier` holds.
fn hash_groups_over(
    context: &Context<'_>,
    prepared: &BTreeMap<Key, &PreparedDeclaration>,
    earlier: &BTreeMap<Key, Kappa>,
) -> BTreeMap<Key, Kappa> {
    let mut ids: BTreeMap<Key, Kappa> = BTreeMap::new();
    // Tarjan's algorithm emits each component after every component it
    // reaches, which is the order the hash chain needs.
    for group in components(prepared) {
        let members: BTreeSet<&Key> = group.iter().collect();
        let mut hasher = context.hasher("lexlean-declaration-group-v2");
        for key in &members {
            hasher.frame("declaration", prepared[*key].text.as_bytes());
        }
        // References leave the group from members of possibly different
        // modules; each is framed relative to the module of the group's
        // first member, which every member of a group shares (a cycle never
        // crosses modules, since imports are acyclic).
        let module = members
            .iter()
            .next()
            .map(|key| key.0.clone())
            .unwrap_or_default();
        let outside: BTreeSet<Key> = members
            .iter()
            .flat_map(|key| prepared[*key].references.iter().cloned())
            .filter(|key| !members.contains(key))
            .collect();
        let id_of = |key: &Key| ids.get(key).or_else(|| earlier.get(key)).copied();
        frame_references(&mut hasher, &module, &outside, &id_of);
        let group_digest = hasher.finish();
        for key in members {
            let mut member = FramedHasher::new("lexlean-declaration-v2");
            member.frame_kappa("group", group_digest);
            member.frame("name", key.1.as_bytes());
            ids.insert(key.clone(), member.finish());
        }
    }
    ids
}

/// The strongly connected components of the reference graph, each after the
/// components it references (iterative Tarjan, so depth is not bounded by the
/// call stack).
fn components(prepared: &BTreeMap<Key, &PreparedDeclaration>) -> Vec<Vec<Key>> {
    let keys: Vec<&Key> = prepared.keys().collect();
    let index_of: BTreeMap<&Key, usize> = keys.iter().enumerate().map(|(i, k)| (*k, i)).collect();
    let edges: Vec<Vec<usize>> = keys
        .iter()
        .map(|key| {
            prepared[*key]
                .references
                .iter()
                .filter_map(|target| index_of.get(target).copied())
                .collect()
        })
        .collect();
    let count = keys.len();
    let mut index = vec![usize::MAX; count];
    let mut low = vec![0; count];
    let mut on_stack = vec![false; count];
    let mut stack = Vec::new();
    let mut next = 0;
    let mut out = Vec::new();
    for root in 0..count {
        if index[root] != usize::MAX {
            continue;
        }
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next;
        low[root] = next;
        next += 1;
        stack.push(root);
        on_stack[root] = true;
        while let Some(&mut (node, ref mut edge)) = work.last_mut() {
            if let Some(&target) = edges[node].get(*edge) {
                *edge += 1;
                if index[target] == usize::MAX {
                    index[target] = next;
                    low[target] = next;
                    next += 1;
                    stack.push(target);
                    on_stack[target] = true;
                    work.push((target, 0));
                } else if on_stack[target] {
                    low[node] = low[node].min(index[target]);
                }
            } else {
                work.pop();
                if let Some(&(parent, _)) = work.last() {
                    low[parent] = low[parent].min(low[node]);
                }
                if low[node] == index[node] {
                    let mut group = Vec::new();
                    while let Some(member) = stack.pop() {
                        on_stack[member] = false;
                        group.push(keys[member].clone());
                        if member == node {
                            break;
                        }
                    }
                    out.push(group);
                }
            }
        }
    }
    out
}
