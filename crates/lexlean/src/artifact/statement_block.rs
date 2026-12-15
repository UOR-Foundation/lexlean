//! Statement and model blocks: one claim's verification result, and the model
//! the claim is stated in, as content-addressed blocks.
//!
//! Each is a map in canonical DAG-CBOR, and its encoding is the `data` payload
//! of exactly one block `{data}`. A block's address is the BLAKE3-256 digest of
//! the block's own bytes, written as a CIDv1 of the codec `dag-cbor`. A block
//! names another only by a link: tag 42 over a zero byte and the CID's bytes.
//! The files a model links to are bytes of any length, each a [`chain`].
//!
//! Only the encodings these maps can hold are written here: text, bytes,
//! links, lists, and maps with text keys. There is no number, float, null, or
//! Boolean to encode, and a [`Verdict`] carries what its state requires, so no
//! statement with a contradictory verdict can be built.

use std::collections::BTreeSet;

use crate::artifact::content_id::Kappa;

/// The kind every statement states.
pub const KIND: &str = "lexlean.statement/1";

/// The kind every model states.
pub const MODEL_KIND: &str = "lexlean.model/1";

/// The largest payload of one block, in bytes. A statement or model whose
/// encoding is longer is refused, never split over blocks.
pub const MAX_PAYLOAD_BYTES: usize = 262_144;

/// CIDv1, codec `dag-cbor`, multihash BLAKE3 of 32 bytes.
const CID_PREFIX: [u8; 4] = [0x01, 0x71, 0x1e, 0x20];

const MAJOR_BYTES: u8 = 2;
const MAJOR_TEXT: u8 = 3;
const MAJOR_LIST: u8 = 4;
const MAJOR_MAP: u8 = 5;

/// The address of a block, by the BLAKE3-256 digest of its bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Link([u8; 32]);

impl Link {
    /// The address of the block whose bytes have this digest. The digest of
    /// anything else (a labeled recipe, a file) is not a block's address.
    #[must_use]
    pub const fn to_block(digest: [u8; 32]) -> Self {
        Self(digest)
    }

    /// The 36 bytes of the CID.
    #[must_use]
    pub fn cid(&self) -> Vec<u8> {
        [CID_PREFIX.as_slice(), &self.0].concat()
    }
}

/// Why no block is written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// The encoding has this many bytes, more than [`MAX_PAYLOAD_BYTES`].
    TooLong(usize),
    /// The statement given as a refutation is not proved.
    NotProved,
    /// The refutation does not state `¬(…)` over exactly the refuted claim.
    NotTheNegation,
    /// The refutation is stated in another model.
    OtherModel,
    /// A model holds no module.
    NoModule,
    /// Two modules of a model have this name.
    RepeatedName(String),
    /// Two sources of a model have this path.
    RepeatedPath(String),
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooLong(length) => write!(
                f,
                "the block's payload is {length} bytes, more than {MAX_PAYLOAD_BYTES}"
            ),
            Self::NotProved => f.write_str("the refutation is not proved"),
            Self::NotTheNegation => f.write_str("the refutation is not the negation of the claim"),
            Self::OtherModel => f.write_str("the refutation is stated in another model"),
            Self::NoModule => f.write_str("the model holds no module"),
            Self::RepeatedName(name) => write!(f, "two modules are named `{name}`"),
            Self::RepeatedPath(path) => write!(f, "two sources have the path `{path}`"),
        }
    }
}

/// Why a claim is uncertain: the registered code its own verification run
/// ended with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unresolved {
    /// Lean rejected the proof (`LLV7002`).
    Rejected,
    /// The run reached a limit (`LLS8002`).
    Limit,
}

/// The identities only a proved claim has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proof {
    /// The κ-label LexLean computes of the attestation. It is an alias: it is
    /// not the digest of this block, and no link is made from it.
    pub lexlean_label: Kappa,
    /// A SHA-256 identity an earlier format gave the claim, if any.
    pub legacy_sha256: Option<[u8; 32]>,
}

/// A proved negation, which refutes the one claim it negates in the one model
/// it is stated in. Made only by [`Refutation::by`], and held against the
/// refuted statement when that is encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refutation {
    block: Link,
    claim: String,
    model: Link,
}

impl Refutation {
    /// The refutation `negation` is, linked by its own block.
    ///
    /// # Errors
    ///
    /// [`Refusal::NotProved`], or why `negation` has no block.
    pub fn by(negation: &Statement) -> Result<Self, Refusal> {
        if !matches!(negation.verdict, Verdict::Proved(_)) {
            return Err(Refusal::NotProved);
        }
        Ok(Self {
            block: negation.block()?.link,
            claim: negation.claim.clone(),
            model: negation.model,
        })
    }
}

/// The negation of a claim, as its refutation states it.
#[must_use]
pub fn negation(claim: &str) -> String {
    format!("¬({claim})")
}

/// The state of a claim, with what each state must say and nothing it must not.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// Lean verified the claim.
    Proved(Proof),
    /// Lean verified the claim's negation (`LLV7019`).
    Refuted(Refutation),
    /// Neither the claim nor its negation is verified.
    Uncertain(Unresolved),
}

/// One claim and what verification established of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    /// The [`Model`] block of the model the claim is stated in.
    pub model: Link,
    /// The verifier, with its version.
    pub verifier: String,
    /// The statement blocks the claim depends on.
    pub deps: Vec<Link>,
    /// The claim's text, as the Lean backend renders it.
    pub claim: String,
    pub verdict: Verdict,
    /// The axioms the verification observed.
    pub axioms: Vec<String>,
}

/// An encoded block and its address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub bytes: Vec<u8>,
    pub link: Link,
}

impl Block {
    fn of(fields: Vec<(&str, Vec<u8>)>) -> Self {
        let bytes = map(fields);
        let link = Link::to_block(digest(&bytes));
        Self { bytes, link }
    }

    /// The block whose one payload is the map of `fields`.
    fn wrapping(fields: Vec<(&str, Vec<u8>)>) -> Result<Self, Refusal> {
        let payload = map(fields);
        if payload.len() > MAX_PAYLOAD_BYTES {
            return Err(Refusal::TooLong(payload.len()));
        }
        Ok(Self::of(vec![("data", octets(&payload))]))
    }
}

/// `bytes` as blocks `{data, next}`, the first linking the second and so on.
/// The first block's link addresses the whole. Payloads are cut from the end,
/// so only the first may be short, and no bytes are one block of none.
#[must_use]
pub fn chain(bytes: &[u8]) -> Vec<Block> {
    let mut blocks: Vec<Block> = Vec::new();
    let mut end = bytes.len();
    loop {
        let start = end.saturating_sub(MAX_PAYLOAD_BYTES);
        let mut fields = vec![("data", octets(&bytes[start..end]))];
        if let Some(next) = blocks.last() {
            fields.push(("next", link(next.link)));
        }
        blocks.push(Block::of(fields));
        if start == 0 {
            break;
        }
        end = start;
    }
    blocks.reverse();
    blocks
}

impl Statement {
    /// The block of this statement.
    ///
    /// # Errors
    ///
    /// [`Refusal::TooLong`], or, for a refuted claim, how its refutation is
    /// not the proved negation of this claim in this model.
    pub fn block(&self) -> Result<Block, Refusal> {
        let mut fields = vec![
            ("kind", text(KIND)),
            ("model", link(self.model)),
            ("verifier", text(&self.verifier)),
            ("deps", list(self.deps.iter().map(|dep| link(*dep)))),
            ("claim", text(&self.claim)),
            ("axioms", list(self.axioms.iter().map(|axiom| text(axiom)))),
        ];
        match &self.verdict {
            Verdict::Proved(proof) => {
                fields.push(("verdict", text("proved")));
                fields.push(("lexlean_label", text(proof.lexlean_label.as_str())));
                if let Some(digest) = &proof.legacy_sha256 {
                    fields.push(("legacy_sha256", octets(digest)));
                }
            }
            Verdict::Refuted(refutation) => {
                if refutation.claim != negation(&self.claim) {
                    return Err(Refusal::NotTheNegation);
                }
                if refutation.model != self.model {
                    return Err(Refusal::OtherModel);
                }
                fields.push(("verdict", text("refuted")));
                fields.push(("diagnostic", text("LLV7019")));
                fields.push(("refutation", link(refutation.block)));
            }
            Verdict::Uncertain(reason) => {
                fields.push(("verdict", text("uncertain")));
                fields.push((
                    "diagnostic",
                    text(match reason {
                        Unresolved::Rejected => "LLV7002",
                        Unresolved::Limit => "LLS8002",
                    }),
                ));
            }
        }
        Block::wrapping(fields)
    }
}

/// One module of a [`Model`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Module {
    pub name: String,
    /// Its path in the project.
    pub path: String,
    /// The first block of its source's [`chain`].
    pub source: Link,
}

/// One other project file a rebuild of a [`Model`] reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct File {
    /// Its path in the project.
    pub path: String,
    /// The first block of its [`chain`].
    pub source: Link,
}

/// The model a claim is stated in: every project file its rebuild reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    /// The first block of the canonical `lexlean.toml`'s [`chain`].
    pub project: Link,
    /// The first block of the canonical lock's [`chain`].
    pub lock: Link,
    /// The claim's import closure, in any order.
    pub modules: Vec<Module>,
    /// The other files, in any order.
    pub files: Vec<File>,
    /// The κ-label of the model's semantic ID. It is an alias, as a proof's is.
    pub lexlean_label: Kappa,
}

impl Model {
    /// The block of this model, its modules by name and its files by path.
    ///
    /// # Errors
    ///
    /// [`Refusal::TooLong`], or that the model holds no module or repeats a
    /// module name or a path.
    pub fn block(&self) -> Result<Block, Refusal> {
        if self.modules.is_empty() {
            return Err(Refusal::NoModule);
        }
        let mut names = BTreeSet::new();
        if let Some(module) = self
            .modules
            .iter()
            .find(|module| !names.insert(&module.name))
        {
            return Err(Refusal::RepeatedName(module.name.clone()));
        }
        let mut paths = BTreeSet::new();
        let mut every = self
            .modules
            .iter()
            .map(|module| &module.path)
            .chain(self.files.iter().map(|file| &file.path));
        if let Some(path) = every.find(|path| !paths.insert(*path)) {
            return Err(Refusal::RepeatedPath(path.clone()));
        }
        let mut modules: Vec<&Module> = self.modules.iter().collect();
        modules.sort_by(|left, right| left.name.cmp(&right.name));
        let mut files: Vec<&File> = self.files.iter().collect();
        files.sort_by(|left, right| left.path.cmp(&right.path));
        Block::wrapping(vec![
            ("kind", text(MODEL_KIND)),
            ("project", link(self.project)),
            ("lock", link(self.lock)),
            (
                "modules",
                list(modules.into_iter().map(|module| {
                    map(vec![
                        ("name", text(&module.name)),
                        ("path", text(&module.path)),
                        ("source", link(module.source)),
                    ])
                })),
            ),
            (
                "files",
                list(files.into_iter().map(|file| {
                    map(vec![
                        ("path", text(&file.path)),
                        ("source", link(file.source)),
                    ])
                })),
            ),
            ("lexlean_label", text(self.lexlean_label.as_str())),
        ])
    }
}

/// The BLAKE3-256 digest of `bytes`, from the one implementation that computes
/// an identity here.
fn digest(bytes: &[u8]) -> [u8; 32] {
    let label = Kappa::of(bytes);
    let nibble = |digit: u8| match digit {
        b'0'..=b'9' => digit - b'0',
        _ => digit - b'a' + 10,
    };
    let mut out = [0; 32];
    for (byte, pair) in out.iter_mut().zip(label.hex().as_bytes().chunks_exact(2)) {
        *byte = (nibble(pair[0]) << 4) | nibble(pair[1]);
    }
    out
}

/// An item's head, its argument in the shortest form that holds it.
fn head(major: u8, argument: usize) -> Vec<u8> {
    let major = major << 5;
    let wide = (argument as u64).to_be_bytes();
    match argument {
        0..=23 => vec![major | wide[7]],
        24..=0xff => vec![major | 24, wide[7]],
        0x100..=0xffff => [&[major | 25], &wide[6..]].concat(),
        0x1_0000..=0xffff_ffff => [&[major | 26], &wide[4..]].concat(),
        _ => [&[major | 27], &wide[..]].concat(),
    }
}

fn octets(value: &[u8]) -> Vec<u8> {
    [head(MAJOR_BYTES, value.len()).as_slice(), value].concat()
}

fn text(value: &str) -> Vec<u8> {
    [head(MAJOR_TEXT, value.len()).as_slice(), value.as_bytes()].concat()
}

fn link(value: Link) -> Vec<u8> {
    // Tag 42, whose head is two bytes, over the CID after one zero byte.
    let target = [[0].as_slice(), &value.cid()].concat();
    [[0xd8, 42].as_slice(), &octets(&target)].concat()
}

fn list(items: impl ExactSizeIterator<Item = Vec<u8>>) -> Vec<u8> {
    let mut out = head(MAJOR_LIST, items.len());
    for item in items {
        out.extend(item);
    }
    out
}

/// A map, its keys in canonical order: shorter first, then bytewise.
fn map(mut fields: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    fields.sort_by_key(|(key, _)| (key.len(), *key));
    let mut out = head(MAJOR_MAP, fields.len());
    for (key, value) in fields {
        out.extend(text(key));
        out.extend(value);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODEL: Link = Link::to_block([0; 32]);

    fn label(pair: &str) -> Kappa {
        Kappa::parse(&format!("blake3:{}", pair.repeat(32))).expect("a label")
    }

    fn proved(pair: &str) -> Verdict {
        Verdict::Proved(Proof {
            lexlean_label: label(pair),
            legacy_sha256: None,
        })
    }

    fn statement(claim: &str, verdict: Verdict) -> Statement {
        Statement {
            model: MODEL,
            verifier: "lexlean-0.5.0".to_owned(),
            deps: Vec::new(),
            claim: claim.to_owned(),
            verdict,
            axioms: Vec::new(),
        }
    }

    fn assert_block(block: &Block, length: usize, address: &str) {
        assert_eq!(block.bytes.len(), length);
        assert_eq!(Kappa::of(&block.bytes).hex(), address);
        assert_eq!(block.link, Link::to_block(digest_from_hex(address)));
    }

    fn digest_from_hex(hex: &str) -> [u8; 32] {
        let mut out = [0; 32];
        for (index, byte) in out.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[2 * index..2 * index + 2], 16).expect("hex");
        }
        out
    }

    // The addresses below are those an independent encoder, written from the
    // format's rules alone, gives the same values. An address fixes every byte
    // of its block.

    #[test]
    fn each_verdict_has_the_independent_encoders_address() {
        let false_claim = "2 + 2 = 5";
        let earlier = |claim, verdict| Statement {
            verifier: "lexlean-0.4.3".to_owned(),
            ..statement(claim, verdict)
        };
        let refuted = Verdict::Refuted(Refutation {
            block: Link::to_block([2; 32]),
            claim: negation(false_claim),
            model: MODEL,
        });
        for (claim, verdict, length, address) in [
            (
                false_claim,
                refuted,
                221,
                "4eb4c29eb278ecfdd755cb44e081f9679d2b12e96cbd2cde0d9ab2d9ea62d52e",
            ),
            (
                "3 + 3 = 6",
                Verdict::Uncertain(Unresolved::Rejected),
                171,
                "b021f444e0400c18965d82515e2bdf1dd4654c3358c9afdef4e7d46ebef89b50",
            ),
            (
                "2 + 3 = 5",
                proved("ab"),
                236,
                "16081503076ac40fdcc0634386f663322a4905fdc9cac137a5dbb8b443de1520",
            ),
        ] {
            assert_block(
                &earlier(claim, verdict).block().expect("fits"),
                length,
                address,
            );
        }
        let limited = statement("2 + 3 = 5", Verdict::Uncertain(Unresolved::Limit));
        assert_block(
            &limited.block().expect("fits"),
            171,
            "457e3a3cdd471ff7a1a38fa0c4c06a3d309c9126e9b47ddf39bc18c2cb2cfe2f",
        );
    }

    #[test]
    fn a_refuted_claim_links_to_the_block_of_its_proved_negation() {
        let claim = "2 + 2 = 5";
        let negated = Statement {
            deps: vec![Link::to_block([1; 32]), Link::to_block([3; 32])],
            axioms: vec!["Quot.sound".to_owned(), "propext".to_owned()],
            ..statement(
                &negation(claim),
                Verdict::Proved(Proof {
                    lexlean_label: label("cd"),
                    legacy_sha256: Some(digest_from_hex(
                        "d66fab0fea0c5aaca348d1cc1c1c6def749ffc80f4b5c8d9d5d19df8204543b7",
                    )),
                }),
            )
        };
        assert_block(
            &negated.block().expect("fits"),
            390,
            "0bfdd6b05ce27952c0532d772b4ec321e7a5eeabdda278b67e1d88450290971e",
        );
        let refutation = Refutation::by(&negated).expect("proved");
        assert_block(
            &statement(claim, Verdict::Refuted(refutation))
                .block()
                .expect("a pair"),
            221,
            "e957df7e6683a0ffaedf5f98423cdd2a2197d829bff84e83956e53e73299f94b",
        );
    }

    #[test]
    fn nothing_but_the_proved_negation_in_the_same_model_refutes() {
        let refuted_by = |negated: &Statement| {
            statement("c", Verdict::Refuted(Refutation::by(negated)?)).block()
        };
        assert!(refuted_by(&statement("¬(c)", proved("ab"))).is_ok());
        for other in ["c = c", "¬(d)", "¬c", "c"] {
            assert_eq!(
                refuted_by(&statement(other, proved("ab"))),
                Err(Refusal::NotTheNegation),
                "{other}"
            );
        }
        let elsewhere = Statement {
            model: Link::to_block([9; 32]),
            ..statement("¬(c)", proved("ab"))
        };
        assert_eq!(refuted_by(&elsewhere), Err(Refusal::OtherModel));
        let uncertain = statement("¬(c)", Verdict::Uncertain(Unresolved::Rejected));
        assert_eq!(refuted_by(&uncertain), Err(Refusal::NotProved));
    }

    fn root(bytes: &[u8]) -> Link {
        chain(bytes)[0].link
    }

    fn module(name: &str, path: &str, source: &[u8]) -> Module {
        Module {
            name: name.to_owned(),
            path: path.to_owned(),
            source: root(source),
        }
    }

    fn file(path: &str, source: &[u8]) -> File {
        File {
            path: path.to_owned(),
            source: root(source),
        }
    }

    fn model() -> Model {
        Model {
            project: root(b"project bytes\n"),
            lock: root(b"lock bytes\n"),
            modules: vec![
                module("Main", "src/Main.lex.tex", b"main source\n"),
                module("Zeta.Last", "aux/Zeta/Last.lex.tex", b"zeta source\n"),
                module("Arith.Base", "lib/Arith/Base.lex.tex", b"base source\n"),
            ],
            files: vec![
                file("z.lexicon", b"z file\n"),
                file("language/prism.arch", b"arch file\n"),
                file("language/extra.arch", b"extra file\n"),
            ],
            lexlean_label: label("ef"),
        }
    }

    #[test]
    fn a_model_has_the_independent_encoders_address_in_any_order() {
        let address = "ffa4d4d22bc0dba3dbae3177f9f0e328e5e02c41d3dd42af11baa3c2ab8f2794";
        let mut model = model();
        assert_block(&model.block().expect("fits"), 706, address);
        model.modules.reverse();
        model.files.reverse();
        assert_block(&model.block().expect("fits"), 706, address);
    }

    #[test]
    fn a_model_without_a_module_or_with_a_repeated_name_or_path_is_refused() {
        let with = |modules, files| Model {
            modules,
            files,
            ..model()
        };
        assert_eq!(with(vec![], vec![]).block(), Err(Refusal::NoModule));
        assert_eq!(
            with(vec![module("A", "x", b""), module("A", "y", b"")], vec![]).block(),
            Err(Refusal::RepeatedName("A".to_owned()))
        );
        let repeated = Err(Refusal::RepeatedPath("x".to_owned()));
        assert_eq!(
            with(vec![module("A", "x", b""), module("B", "x", b"")], vec![]).block(),
            repeated
        );
        assert_eq!(
            with(vec![module("A", "x", b"")], vec![file("x", b"")]).block(),
            repeated
        );
    }

    #[test]
    fn a_chain_is_cut_from_the_end_and_each_block_links_the_next() {
        let full = MAX_PAYLOAD_BYTES;
        for (size, first, count) in [
            (0, 0, 1),
            (1, 1, 1),
            (full - 1, full - 1, 1),
            (full, full, 1),
            (full + 1, 1, 2),
            (3 * full + 7, 7, 4),
        ] {
            let bytes: Vec<u8> = (0..size).map(|index| (index % 251) as u8).collect();
            let blocks = chain(&bytes);
            assert_eq!(blocks.len(), count, "{size}");
            let mut rest = bytes.as_slice();
            for (index, block) in blocks.iter().enumerate() {
                let length = if index == 0 { first } else { full };
                let (payload, after) = rest.split_at(length);
                rest = after;
                let mut fields = vec![("data", octets(payload))];
                if let Some(next) = blocks.get(index + 1) {
                    fields.push(("next", link(next.link)));
                }
                assert_eq!(block.bytes, map(fields), "{size}: block {index}");
                assert_eq!(block.link, Link::to_block(digest(&block.bytes)));
            }
            assert!(rest.is_empty());
        }
    }

    #[test]
    fn a_chain_and_a_wrapped_map_have_hologram_shells_addresses() {
        let bytes: Vec<u8> = (0..262_149_u32).map(|index| (index % 251) as u8).collect();
        let blocks = chain(&bytes);
        assert_eq!(blocks.len(), 2);
        assert_block(
            &blocks[0],
            58,
            "f742e3a4e31177640a708b675cc33e165c89e0b7d9b0033f47f4023ab94d76c4",
        );
        assert_block(
            &blocks[1],
            262_155,
            "3fdcbb46632c35f7b1eac5cc1823c2636bbaebe2f065e155b7c4d557554f04d1",
        );
        let axioms = ["propext", "Quot.sound"];
        let value = vec![
            ("statement", text("P")),
            ("verdict", text("proved")),
            ("axioms", list(axioms.iter().map(|axiom| text(axiom)))),
            // The unsigned integer 23, which no block here holds.
            ("n", head(0, 23)),
            ("bytes", octets(&[0, 1, 2, 0xff])),
        ];
        let block = Block::wrapping(value).expect("fits");
        assert_eq!(
            Kappa::of(&block.bytes).hex(),
            "d36b315640a859878a27c1182df8d7b9f8e78c931b4c83f8a6ac10f7318a1fe3"
        );
    }

    #[test]
    fn a_head_is_the_shortest_that_holds_its_argument() {
        assert_eq!(head(MAJOR_BYTES, 23), [0x57]);
        assert_eq!(head(MAJOR_BYTES, 24), [0x58, 24]);
        assert_eq!(head(MAJOR_BYTES, 255), [0x58, 255]);
        assert_eq!(head(MAJOR_BYTES, 256), [0x59, 1, 0]);
        assert_eq!(head(MAJOR_BYTES, 65_535), [0x59, 255, 255]);
        assert_eq!(head(MAJOR_BYTES, 65_536), [0x5a, 0, 1, 0, 0]);
    }

    #[test]
    fn a_statement_longer_than_one_payload_is_refused_and_not_split() {
        let sized = |length: usize| statement(&"x".repeat(length), proved("ab"));
        // A claim this long has a five-byte head, whatever its exact length.
        let rest = sized(100_000).block().expect("fits").bytes.len() - 5 - 6 - 100_000;
        let longest = MAX_PAYLOAD_BYTES - rest;
        assert!(sized(longest).block().is_ok());
        assert_eq!(
            sized(longest + 1).block(),
            Err(Refusal::TooLong(MAX_PAYLOAD_BYTES + 1))
        );
    }

    #[test]
    fn a_link_is_tag_42_over_a_zero_byte_and_the_cid() {
        let encoded = link(Link::to_block([7; 32]));
        assert_eq!(
            encoded[..9],
            [0xd8, 0x2a, 0x58, 0x25, 0, 1, 0x71, 0x1e, 0x20]
        );
        assert_eq!(encoded[9..], [7; 32]);
    }
}
