# A worked example: one κ, the media it answers

Every answer below is what the built module gave. Each was produced by the test's driver (`test/KernelCases.lean`) on
the request shown, after `test.sh` built it. A request is written with `⇥` for its tab, and a label is shortened to
its first and last digits after it has been shown whole.

## The seed

A semantic module of language 1.2 with one definition, as a person might write it:

```
definition{
  name: double,
  parameters: [n : Nat],
  result: Nat,
  body: (n + n)
}
```

## One seed, its facets

`application/x.lexlean.ccmas ⇥ seed` gives the module's code-module tree, 331 bytes of canonical S-expressions under
the mapping `lexlean/ccmas/1`. Every other facet is of the module this tree states:

```
(3:mod 15:lexlean/ccmas/1 (3:str 25:lexlean/semantic-module/3) (4:call 10:definition (4:body (4:call 3:add (4:left (4:call 3:var (4:name (3:str 1:n)))) (5:right (4:call 3:var (4:name (3:str 1:n)))))) (4:name (3:str 6:double)) (10:parameters (4:list (3:obj (4:name (3:str 1:n)) (4:type (4:call 3:nat))))) (6:result (4:call 3:nat))))
```

`kappa ⇥ seed` gives the module's κ, which is the BLAKE3 of those bytes (checked with a BLAKE3 written from its
specification, and it is the label the pinned uor-addr gives them under its code-module realization):

```
blake3:bd1150ad2c09bc2fe9bee45cdc960cf01bc50db3e8c072fe3eb69b8940c40006
```

`application/json ⇥ seed` gives the module's canonical JSON, 254 bytes:

```json
{"declarations":[{"body":{"kind":"add","left":{"kind":"var","name":"n"},"right":{"kind":"var","name":"n"}},"kind":"definition","name":"double","parameters":[{"name":"n","type":{"kind":"nat"}}],"result":{"kind":"nat"}}],"spec":"lexlean/semantic-module/3"}
```

`application/x-tex ⇥ seed` gives the notation, as the compiler's formatter writes it:

```
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

`application/x.lexlean.manifest ⇥ seed` gives the manifest, 399 bytes: the tree as the source, and each facet by
its role, its media type and the label of its content (here on three lines; it is one, its parts one space apart):

```
(8:manifest 18:lexlean/manifest/1 (6:source 71:blake3:bd1150ad2c09bc2fe9bee45cdc960cf01bc50db3e8c072fe3eb69b8940c40006 27:application/x.lexlean.ccmas 15:lexlean/ccmas/1)
 (5:facet 4:json 16:application/json 71:blake3:3b4183a06abdaa0f2a922cc41d3d6c99c9f2ad7b3167523bccf3904a61502fcb)
 (5:facet 8:notation 17:application/x-tex 71:blake3:6c0d3139520a9b549e2c7478cd9369f93b1b4c7f842ded6df0372e74596af0c6))
```

`application/x.lexlean.bundle ⇥ seed` gives them all, the manifest first and then the tree, each content under its
own label and length:

```
application/x.lexlean.manifest⇥blake3:e1526703676529c8b278cbba584b929b99fd6a4e2ecff860e2f60f76974d40fd⇥399
(8:manifest 18:lexlean/manifest/1 … )
application/x.lexlean.ccmas⇥blake3:bd1150ad2c09bc2fe9bee45cdc960cf01bc50db3e8c072fe3eb69b8940c40006⇥331
(3:mod 15:lexlean/ccmas/1 … )
application/json⇥blake3:3b4183a06abdaa0f2a922cc41d3d6c99c9f2ad7b3167523bccf3904a61502fcb⇥254
{"declarations":[ … ],"spec":"lexlean/semantic-module/3"}
application/x-tex⇥blake3:6c0d3139520a9b549e2c7478cd9369f93b1b4c7f842ded6df0372e74596af0c6⇥76
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

`⇥ seed`, the empty media type, lists the facets: `application/x.lexlean.ccmas`, `application/json`,
`application/x-tex`, `application/x.lexlean.manifest`, `application/x.lexlean.bundle`.

Each answer conforms to its own media type and to no other: of the tree, the JSON, the notation, the manifest, the κ
and the bundle, `conforms` says yes once and no five times.

## Two spellings, one κ

The notation above is another spelling of the seed. Asked for its κ, `kappa ⇥ definition{name: double, …}`, the kernel
answers the same label, `blake3:bd11…0006`. So the identity is of the module, and how a source is laid out is no
part of it.

## The κ alone

Now the caller holds only the label, and a store, which here is the bundle above. `generateFrom` takes the store and
`application/x-tex ⇥ blake3:bd11…0006`, and answers the notation:

```
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

With `application/json ⇥ blake3:bd11…0006` it answers the canonical JSON, and with
`application/x.lexlean.ccmas ⇥ blake3:bd11…0006` the tree. One κ went in, and three media came out, each generated
from the module the store's tree states. The kernel reads no facet from a store but the tree.

## A module the canonical JSON cannot state

A module whose body is the string `"κ"`:

| Request | Answer |
|---|---|
| `kappa ⇥ seed` | `blake3:6b949dff1341d6a22bc6cb65b88b29f54964c1c2fb99631f0e38fb33b9ce2fb6` |
| `application/x-tex ⇥ seed` | `definition{name: letter, parameters: [], result: String, body: "κ"}` |
| `application/json ⇥ seed` | `refused: the module holds a number that is no integer, a repeated member name, or a scalar outside ASCII and Latin-1, so it has no canonical JSON (KA-03); its tree and its kappa do not depend on that` |

It has a tree, a κ and a notation. It has no canonical JSON, and that facet says why. Its manifest states the one
facet, the notation.

## A document's linked κ

The κ above is of the body. The same body in two documents:

```
\begin{lexlean}{One}                      \begin{lexlean}{Two}
\useglossary{lexlean.std.nat@1.2.0}       \useglossary{lexlean.std.nat@1.2.0}
\title{Natural number addition}           \importmodule{LexLeanStd.Text}
\begin{semanticmodule}                    \title{Natural number addition}
definition{name: double, …}               \begin{semanticmodule}
\end{semanticmodule}                      definition{name: double, …}
\end{lexlean}                             \end{semanticmodule}
                                          \end{lexlean}
```

`generateLinked` takes an environment that states the linked κ of each import, here the line
`LexLeanStd.Text ⇥ blake3:3cb9…4815`. `application/x.lexlean.linked ⇥ One` gives the record:

```
(6:linked 16:lexlean/linked/1 (4:body 71:blake3:bd1150ad2c09bc2fe9bee45cdc960cf01bc50db3e8c072fe3eb69b8940c40006) (8:glossary 21:lexlean.std.nat@1.2.0))
```

and `application/x.lexlean.linked ⇥ Two` the record with its import:

```
(6:linked 16:lexlean/linked/1 (4:body 71:blake3:bd1150ad2c09bc2fe9bee45cdc960cf01bc50db3e8c072fe3eb69b8940c40006) (8:glossary 21:lexlean.std.nat@1.2.0) (6:import 15:LexLeanStd.Text 71:blake3:3cb9cd6d48e8aedd69a59d6ad1f10bf666411da9ac148e8dfeb36c4334964815))
```

`kappa` is the label of the record:

| The environment states of `LexLeanStd.Text` | `kappa ⇥ One` | `kappa ⇥ Two` |
|---|---|---|
| `blake3:3cb9…4815` | `blake3:e118…f292` | `blake3:2ac5…6193` |
| `blake3:5505…998d`, another | `blake3:e118…f292` | `blake3:394a…14cd` |
| nothing | | `refused: the document imports LexLeanStd.Text, and the environment states no kappa for it` |

One body has one κ and two linked κ, because one document imports and the other does not. When what `Two` imports
changes, the linked κ of `Two` changes and that of `One` does not.

## Refusals

Of a seed:

| Request | Answer |
|---|---|
| `text/plain ⇥ seed` | `refused: the kernel has no facet of media type text/plain, and its facets are application/x.lexlean.ccmas, application/json, application/x-tex, application/x.lexlean.manifest and application/x.lexlean.bundle` |
| `kappa ⇥ [3,1,2]` | `refused: the seed is no semantic module of language 1.2, so it has no code-module tree and no kappa` |
| `kappa ⇥ )(` | the same refusal |

Of a κ, with the bundle as the store:

| Request | Answer |
|---|---|
| the κ of another module, which the store does not hold | `refused: the store holds no code-module tree of blake3:a438…cb59` |
| `application/x-tex ⇥ double` | `refused: double is no kappa, which is blake3: and 64 lowercase hexadecimal digits` |

## Negative controls: a store is not trusted

**Another tree under the module's label.** The store has one entry that states the label `blake3:bd11…0006` over the
tree of a module `twice`. `sound` says the store is not sound, and asked for that κ the kernel answers:

```
refused: the store's entry of blake3:bd11…0006 is not a code-module tree of that kappa, so nothing is generated from it
```

**Bytes that are no tree, under their own true label.** The store has one entry whose content is `(3:mod 5:empty)`,
labelled with the BLAKE3 of exactly those bytes. uor-addr would label those bytes too: its code-module realization
accepts any well-formed S-expression. The label is honest and the kernel still refuses, by the same rule, because
`valid` says the bytes are not what the mapping writes of any module.

**The manifest of another module.** The store has the manifest of `twice`, then the tree and the facets of
`double`, each under its own true label. It is a sound store: `sound` says yes. It is no bundle: `conforms` says no,
because it is not what the kernel writes of the module its tree states. Asked for the κ of `double` with
`application/x-tex`, the kernel still answers the notation of `double`, since it generates from the tree and reads
neither a manifest nor a notation from a store.

## What the example does not show

It shows the identity and the routing. It shows no semantic preservation (that a facet means what the module means is
checked nowhere here beyond the round trips of the tree and of the notation), no walk of a lineage, and no
generator of Lean 4 or Rust. The laws are exercised by running and are not proved.
