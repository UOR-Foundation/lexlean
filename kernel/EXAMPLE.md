# A worked example: one κ, the media it answers

Every answer below is what the built module gave. Each was produced by the test's driver (`test/KernelCases.lean`) on
the request shown, after `test.sh` built it. A request is written with `⇥` for its tab.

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

`kappa ⇥ seed` gives the module's κ, which is the SHA-256 of those bytes (checked with Python's own, and it is the
label the pinned uor-addr gives them under its code-module realization):

```
sha256:3538d19e8540509460b77fc2695794fa4049089d2563f7e148a85c7839507451
```

`application/json ⇥ seed` gives the module's canonical JSON:

```json
{"declarations":[{"body":{"kind":"add","left":{"kind":"var","name":"n"},"right":{"kind":"var","name":"n"}},"kind":"definition","name":"double","parameters":[{"name":"n","type":{"kind":"nat"}}],"result":{"kind":"nat"}}],"spec":"lexlean/semantic-module/3"}
```

`application/x-tex ⇥ seed` gives the notation, as the compiler's formatter writes it:

```
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

`application/x.lexlean.manifest ⇥ seed` gives the manifest: the tree as the source, and each facet by its role, its
media type and the label of its content (here on three lines; it is one, its parts one space apart):

```
(8:manifest 18:lexlean/manifest/1 (6:source 71:sha256:3538d19e8540509460b77fc2695794fa4049089d2563f7e148a85c7839507451 27:application/x.lexlean.ccmas 15:lexlean/ccmas/1)
 (5:facet 4:json 16:application/json 71:sha256:75d1e55160d3e521d4532053ef5ca4c0b7bb619b64b9b138243d8d47c93405bb)
 (5:facet 8:notation 17:application/x-tex 71:sha256:ef91f9e39f864a226ce3449858914faeb9b922cb76a6f4b87fa81c1e4e61bb1a))
```

`application/x.lexlean.bundle ⇥ seed` gives them all, the manifest first and then the tree, each content under its
own label and length:

```
application/x.lexlean.manifest⇥sha256:b3036f502e04ce5d5473a0ee1a14b5b01b73be0dd910af17a9e5325a2ea48053⇥399
(8:manifest 18:lexlean/manifest/1 … )
application/x.lexlean.ccmas⇥sha256:3538d19e8540509460b77fc2695794fa4049089d2563f7e148a85c7839507451⇥331
(3:mod 15:lexlean/ccmas/1 … )
application/json⇥sha256:75d1e55160d3e521d4532053ef5ca4c0b7bb619b64b9b138243d8d47c93405bb⇥254
{"declarations":[ … ],"spec":"lexlean/semantic-module/3"}
application/x-tex⇥sha256:ef91f9e39f864a226ce3449858914faeb9b922cb76a6f4b87fa81c1e4e61bb1a⇥76
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

`⇥ seed`, the empty media type, lists the facets: `application/x.lexlean.ccmas`, `application/json`,
`application/x-tex`, `application/x.lexlean.manifest`, `application/x.lexlean.bundle`.

Each answer conforms to its own media type and to no other: of the tree, the JSON, the notation, the manifest, the κ
and the bundle, `conforms` says yes once and no five times.

## Two spellings, one κ

The notation above is another spelling of the seed. Asked for its κ, `kappa ⇥ definition{name: double, …}`, the kernel
answers the same label, `sha256:3538…7451`. So the identity is of the module, and how a source is laid out is no
part of it.

## The κ alone

Now the caller holds only the label, and a store, which here is the bundle above. `generateFrom` takes the store and
`application/x-tex ⇥ sha256:3538…7451`, and answers the notation:

```
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

With `application/json ⇥ sha256:3538…7451` it answers the canonical JSON, and with
`application/x.lexlean.ccmas ⇥ sha256:3538…7451` the tree. One κ went in, and three media came out, each generated
from the module the store's tree states. The kernel reads no facet from a store but the tree.

## A module the JSON label could not name

A module whose body is the string `"κ"`:

| Request | Answer |
|---|---|
| `kappa ⇥ seed` | `sha256:38a1bedd5150ea258f59e853a0c2465dd548cdf22e56323f0b86536101ad264b` |
| `application/x-tex ⇥ seed` | `definition{name: letter, parameters: [], result: String, body: "κ"}` |
| `application/json ⇥ seed` | `refused: the module holds a number that is no integer, a repeated member name, or a scalar outside ASCII and Latin-1, so it has no canonical JSON (KA-03); its tree and its kappa do not depend on that` |

It has a tree, a κ and a notation. It has no canonical JSON, and that facet says why. Its manifest states the one
facet, the notation.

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
| the κ of another module, which the store does not hold | `refused: the store holds no code-module tree of sha256:46fe…5769` |
| `application/x-tex ⇥ double` | `refused: double is no kappa, which is sha256: and 64 lowercase hexadecimal digits` |

## Negative controls: a store is not trusted

**Another tree under the module's label.** The store has one entry that states the label `sha256:3538…7451` over the
tree of a module `twice`. `sound` says the store is not sound, and asked for that κ the kernel answers:

```
refused: the store's entry of sha256:3538…7451 is not a code-module tree of that kappa, so nothing is generated from it
```

**Bytes that are no tree, under their own true label.** The store has one entry whose content is `(3:mod 5:empty)`,
labelled with the SHA-256 of exactly those bytes. uor-addr would label those bytes too: its code-module realization
accepts any well-formed S-expression. The label is honest and the kernel still refuses, by the same rule, because
`valid` says the bytes are not what the mapping writes of any module.

**The manifest of another module.** The store has the manifest of `twice`, then the tree and the facets of
`double`, each under its own true label. It is a sound store: `sound` says yes. It is no bundle: `conforms` says no,
because it is not what the kernel writes of the module its tree states. So is the tree of `double` beside the
notation of `twice`, and so are the facets of `double` with no manifest. Asked for the κ of `double` with
`application/x-tex`, the kernel still answers the notation of `double`, since it generates from the tree and reads no
notation from a store.

## What the identity covers

The κ is of the module's body. The same body in a document named `One` with no import, and in a document named `Two`
that imports `LexLeanStd.Text`, has the one κ above, and so have the body alone, another spelling of it, and its
JSON. Another body has another. So this κ says nothing of what a module's imports resolve to.

## What the example does not show

It shows the identity and the routing. It shows no semantic preservation (that a facet means what the module means is
checked nowhere here beyond the round trips of the tree and of the notation), no walk of a lineage, and no
generator of Lean 4 or Rust. The laws are exercised by running and are not proved.
