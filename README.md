# xmip-core-report-euci

EUCI, as the Regulation Quest probes it (ADR-0072, amendment 2026-12-09). EU
classified information in communication and information systems: Council
Decision (EU) 2026/569, in force from 2026-12-22, with Commission Decision
(EU, Euratom) 2015/444, Chapter 5: the wire, the keys, what is audited and
nothing sent unasked, and accreditation, emanations and approved products
closed outside Xmip.

| Item | What it is |
| --- | --- |
| `Euci` | The `report::Regulation`, offered on every surface as `EUCI`, its requirements in order |
| `tests.rs` | Every state of every probe, and every word the regulation says held to ADR-0072 clause 8 (`report::fixture::held_to_its_words`) |

Each requirement, its citation and what its probe finds is tabled once, in
ADR-0072's amendment of 2026-12-09; the text read, and when, is in
`src/lib.rs`. A finding is evidence, a gap or not applicable, never a
verdict: whether an installation meets the regulation is its owner's legal
judgment.

`xmip-core-operate` composes it among the regulations every surface offers,
the Regulation Report's choices (`reports::regulations()`); nothing else
names it.

`architecture.toml` carries the maturity.

## Verification

The included workflow is manual-only and calls the versioned shared workflow at
`xmip-io/.github@v1`.
