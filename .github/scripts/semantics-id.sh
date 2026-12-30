#!/usr/bin/env bash
# The compiler-semantics IDs of the `compiler_semantics = "..."` lines on
# stdin, one per line; `$1` is a line prefix (`-` or `+` for a diff).
#
# Two grammars, one strict and one stricter, because an ID the relocker can
# read is not always one it may move:
# - `semantics_ids` recognises an ID: 64 lowercase hex digits, bare (the
#   SHA-256 IDs before the lock schema moved to BLAKE3 on v0.4) or labelled
#   `blake3:`. A bare ID on this line is a fixture's deliberate legacy pin,
#   read so that a lock moving one is put back rather than taken for
#   unreadable.
# - `census_ids` admits an ID to the census of what a language's locks carry
#   and as what the compiler writes: `blake3:` and 64 lowercase hex digits,
#   nothing else. A legacy pin is never a language's ID, however many locks
#   carry it, and a compiler that wrote any other form (another label, a bare
#   digest, another length) has changed what this script follows.
# Anything else is no ID at all: the bare-hex pattern these replace read a
# `blake3:` ID as none, and relock-identity then kept every lock it should
# have moved.
SEMANTICS_ID='\(blake3:\)\{0,1\}[0-9a-f]\{64\}'
CENSUS_ID='blake3:[0-9a-f]\{64\}'
semantics_ids() {
    sed -n "s/^${1:-}compiler_semantics = \"\(${SEMANTICS_ID}\)\"\$/\1/p"
}
census_ids() {
    sed -n "s/^${1:-}compiler_semantics = \"\(${CENSUS_ID}\)\"\$/\1/p"
}
