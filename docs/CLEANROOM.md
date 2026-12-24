# Clean-Room Process

Goal: the implementation is written from a behavioral specification derived from public
documentation, observational testing, and read-only inspection of data/assets — not from
decompiled or original source code. This strengthens the clean-room position (see
`docs/LEGAL.md` and `docs/legal/LEGAL_REVIEW.md`) and quality: the specification is first verified
against data, then implemented.

## Roles

- **Researcher (RE)** studies public documentation, observable behaviour, save/asset data and
  frame captures, and writes only specifications in `docs/specs/`. Does not write project code
  and must not use decompiled assemblies, original C# code or copied assets as a source.
  Historical specs that cite a decompiled reference are flagged in
  `docs/legal/LEGAL_REVIEW.md` for human review/re-derivation, not silently rewritten.
- **Implementer** reads the specification and tests. Decompiled code and original source are not
  passed to them and do not enter their context.
- **Critic** checks that every item of the specification is confirmed by data or
  marked as a hypothesis, that sources comply with this policy, and that the implementation does
  not go beyond the specification.

## Firewall

- Only `docs/specs/*.md`, `docs/reference/*.md`,
  data, references, and tests enter the implementer's context.
- The specification describes **observable behavior**: inputs, outputs, formulas,
  constants, order, edge cases. No C# fragments and no line-by-line
  translation; names of the original's internal methods are not carried over.
- The "Source" section refers to public documentation, data, measurements or an observed
  reference version, but does not quote code or cite decompiled source as a basis.
- If an implementation already exists, the specification describes the required behavior and
  discrepancies from it, rather than a patch to the code.

## Specification Format

```markdown
# <System>

Status: confirmed | partial | hypothesis
Source: <data / capture / reference of version X>

## Behavior

## Constants

| name | value | how measured |

## Edge cases

## Open questions
```

## Rules

1. Each item is either measured on data or marked "hypothesis".
2. The implementation is confirmed by a test; the test refers to a specification item.
3. The specification is updated on a new measurement rather than silently rewritten.
4. References and user saves are not committed.
