# A worked example: one κ, two media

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

## One seed, four facets

`application/json ⇥ seed` gives the canonical form. Every other facet is generated from these 254 bytes:

```json
{"declarations":[{"body":{"kind":"add","left":{"kind":"var","name":"n"},"right":{"kind":"var","name":"n"}},"kind":"definition","name":"double","parameters":[{"name":"n","type":{"kind":"nat"}}],"result":{"kind":"nat"}}],"spec":"lexlean/semantic-module/3"}
```

`kappa ⇥ seed` gives its κ-label, which is the SHA-256 of those bytes (checked with Python's own):

```
sha256:75d1e55160d3e521d4532053ef5ca4c0b7bb619b64b9b138243d8d47c93405bb
```

`application/x-tex ⇥ seed` gives the notation, as the compiler's formatter writes it:

```
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

`application/x.lexlean.bundle ⇥ seed` gives both, each content under its own label and length:

```
application/json⇥sha256:75d1e55160d3e521d4532053ef5ca4c0b7bb619b64b9b138243d8d47c93405bb⇥254
{"declarations":[ … ],"spec":"lexlean/semantic-module/3"}
application/x-tex⇥sha256:ef91f9e39f864a226ce3449858914faeb9b922cb76a6f4b87fa81c1e4e61bb1a⇥76
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

`⇥ seed`, the empty media type, lists the facets: `application/json`, `application/x-tex`,
`application/x.lexlean.bundle`.

Each answer conforms to its own media type and to no other: `conforms` says yes once and no three times of each.

## Two spellings, one κ

The notation above is another spelling of the seed. Asked for its κ, `kappa ⇥ definition{name: double, …}`, the kernel
answers the same label:

```
sha256:75d1e55160d3e521d4532053ef5ca4c0b7bb619b64b9b138243d8d47c93405bb
```

So the identity is of the form, and how a source is laid out is no part of it.

## The κ alone

Now the caller holds only the label, and a store, which here is the bundle above. `generateFrom` takes the store and
`application/x-tex ⇥ sha256:75d1…05bb`, and answers the notation:

```
definition{name: double, parameters: [n : Nat], result: Nat, body: (n + n)}
```

With `application/json ⇥ sha256:75d1…05bb` it answers the form, and with `kappa ⇥ sha256:75d1…05bb` the label itself.
One κ went in, and two media came out, each from the one form the store holds under that κ.

## Refusals

Of a seed:

| Request | Answer |
|---|---|
| `text/plain ⇥ seed` | `refused: the kernel has no facet of media type text/plain, and its facets are application/json, application/x-tex and application/x.lexlean.bundle` |
| `application/json ⇥ )(` | `refused: the seed is neither one JSON document nor a semantic module of language 1.2, so it has no canonical form and no kappa` |
| `application/json ⇥` a module whose body is the string `"κ"` | `refused: the seed is a semantic module, but its form holds a number that is no integer, a repeated member name, or a scalar outside ASCII and Latin-1, and the kappa of such a form is not defined (KA-03)` |

Of a κ, with the bundle as the store:

| Request | Answer |
|---|---|
| a label the store does not hold | `refused: the store holds no canonical form of sha256:9341…43a4` |
| `application/x-tex ⇥ double` | `refused: double is no kappa, which is sha256: and 64 lowercase hexadecimal digits` |

## Negative controls: a store is not trusted

**Another content under the form's label.** The store has one entry that states the label `sha256:75d1…05bb` over the
bytes of an empty module. `conforms` says the store is no bundle, and asked for that κ the kernel answers:

```
refused: the store's entry of sha256:75d1…05bb is not a canonical form of that kappa, so nothing is generated from it
```

**A content that is not canonical, under its own true label.** The store has one entry whose content is the same empty
module written with spaces, labelled with the SHA-256 of exactly those bytes. The label is honest and the kernel
still refuses, by the same rule: a κ is the label of a canonical form, and of no other bytes that say the same thing.

**The form of one module beside the notation of another.** The store has the form of `double` and the notation of a
module `twice`, each under its own true label. It is a sound store: `sound` says yes. It is no bundle: `conforms`
says no, because the notation does not read back to the form beside it. Asked for the κ of `double` with
`application/x-tex`, the kernel still answers the notation of `double`, since it generates from the form and reads
no notation from a store.

## What the identity covers

The κ is of the module's body. The same body in a document named `One` with no import, and in a document named `Two`
that imports `LexLeanStd.Text`, has the one κ above, and so have the body alone and the form itself. Another body
has another. So this κ says nothing of what a module's imports resolve to.

## What the example does not show

It shows the identity and the routing. It shows no semantic preservation (that a facet means what the form means is
checked nowhere here beyond the round trip of the notation), no lineage, and no generator of Lean 4 or Rust. The laws
are exercised by running and are not proved.
