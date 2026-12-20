# Schematron and the SBGN reference maps

Keep `validate_schematron` opt-in. The basic phase of [libSBGN 2aae05b](https://github.com/sbgn/libsbgn/tree/2aae05b/validation/rules)
reports 69 findings on 9 of 59 maps in `tests/data/{AF,ER,PD}`. Three cards illustrate symbols
and incomplete connections. Six smaller examples show isolated glyphs. All 16 distinct
rule IDs have an explanation in the maps. Some of those rules also reject valid connections
elsewhere. Suppressing the 16 IDs would hide real mistakes.

This audit for [issue 103](https://github.com/matthiaskoenig/libsbgnpy/issues/103) compares
the XML with the current language definitions, regardless of the version on a fixture.
The PD card declares L1V1.3, the ER card L1V2.0 and the AF card only a language.
Use the following editions for the section numbers below.

- [AF L1V1.2](https://github.com/combine-org/combine-specifications/blob/main/specifications/files/sbgn.af.level-1.version-1.2.pdf)
- [ER L1V2.0](https://github.com/combine-org/combine-specifications/blob/main/specifications/files/sbgn.er.level-1.version-2.pdf)
- [PD L1V2.1](https://sbgn.github.io/downloads/specifications/pd_level1_version2_1.pdf)
- [SBGN-ML 0.3](https://github.com/combine-org/combine-specifications/blob/main/specifications/files/sbgnml.version-0.3.release-1.pdf) (ML)

## Findings on the cards

Counts are individual failed assertions. An arc can fail both endpoint checks. For an
equivalence arc the lack of an arrowhead can hide a reversal in the XML. The language
specifies the origin and target, and ML §2.14 stores them as `source` and `target`.

| Card and rule | Count | Evidence and decision |
| --- | ---: | --- |
| AF `af10111` | 1 | Map fragment. NOT `glyph33` has no input. AF §2.9.3 requires one. |
| AF `af10112`, `af10113` | 3 each | Map direction. `arc0`, `arc6`, `arc7` start at a tag or terminal and end at an activity. Reverse them for AF §2.8.6. Compare `arc8` on the same card. |
| ER `er10102` | 1 | Map endpoint. Assignment `arc2` targets entity `glyph22`. Its child state variable `glyph22a` is the appropriate target under ER §2.2.1.1. |
| ER `er10104` | 2 | Map direction. In the interaction group, `arc3` and `arc4` point into circle `glyph32`. ER §2.2.1.2 draws arrows from the circle to interactors. ML §2.15 uses the circle as source, as does `arc5`. Binary interactions without a circle are a separate case. |
| PD `pd10104` | 1 | Map fragment. Dissociation `glyph56` has no consumption arc. PD §2.6.5 requires one. |
| PD `pd10108` | 1 | Map fragment. Association `glyph54` has no production arc. PD §2.6.4 requires one. |
| PD `pd10111` | 3 | Map fragments. OR, NOT and AND (`glyph44` to `glyph46`) lack the single output in PD §§2.9.1-2.9.3. |
| PD `pd10125`, `pd10142` | 1 each | Map endpoints. Logic arc `arc4` joins two unspecified entities (`glyph28`, `glyph32`). Neither is an operator. PD §§2.9, 2.10.1 and 3.4.1 allow an entity target for an equivalence operator, which is absent here. Both rules need updating for that case. |
| PD `pd10126` | 1 | Map fragment. NOT `glyph45` also lacks its one input (PD §2.9.3). |
| PD `pd10127`, `pd10128` | 3 each | Map direction. `arc1`, `arc2`, `arc3` start at terminals or a tag and end at entity pool nodes (EPNs). PD §2.12.2 specifies the reverse. Compare `arc0`. |
| PD `pd10131` | 15 | Map examples, including complex `glyph5`. PD §3.5.1 rule 4 recommends connecting each EPN. The upstream error severity overstates a “should”. |
| PD `pd10132` | 12 | Map fragments. Ten process nodes lack ports. `glyph51` and `glyph52` each have one. ML §2.10 requires two. |
| PD `pd10141` | 8 | Map fragments. Six ordinary processes have no flux connection. `glyph51` and `glyph52` each show just one side. PD §3.5.2.1 requires both sides. Counting two arcs alone cannot establish this. |

The remaining ten findings are all `pd10131` in PD. The counts are one for
`annotation.sbgn`, three for `labeledCloneMarker.sbgn`, three for `multimer2.sbgn`,
one for `statesType2.sbgn` and one each for `utf8_test_case_with_byte_order_mark.sbgn`
and `utf8_test_case_without_byte_order_mark.sbgn`. Preserve these focused examples.
Adding unrelated reactions would change what they demonstrate.

## Coverage beyond the cards

These are gaps in the **basic phase**. The default validator separately checks the
schema and [language vocabularies](specifications.md). The examples in
`crates/core/tests/triage.rs` isolate the relevant predicates. They use schematic
coordinates and do not test layout.

### Process Description

PD Appendix E.4 lists the changes from 1.3 to 2.0. Several new concepts use existing
XML classes. Review the context and connections as well as the spelling.

| Feature | Basic phase and needed change |
| --- | --- |
| Equivalence operator (§§2.9.4, 2.10.1, 3.4.1, 3.5.6) | `pd10124`, `pd10125` and `pd10142` know only AND, OR and NOT. Require two or more incoming logic arcs from EPNs and one outgoing logic arc to an EPN for `equivalence`. Check two ports (ML §2.10). Keep the operator distinct from an `equivalence arc`. Pool overlap is a separate semantic question. |
| Submap terminal and tag (§§2.3.5, 2.12.2, 3.5.5) | `pd10127` omits compartment origins. `pd10128` accepts a bare submap as well as a terminal. Check terminal containment and the references between maps separately. |
| Empty set (§2.4.7) | ML keeps `source and sink`. `pd10103` and `pd10107` constrain each direction separately. Both limits match the current definition. |
| Subunits (§§2.3.4, 3.4.1) | `pd10130` checks only arcs starting at a direct child of a complex. Also inspect incoming arcs and nesting. Its diagnostic selects the first non-complex child ID across the map, which can misidentify the offending subunit. |
| Annotation and shape changes (§§2.11.1, 2.3.2, 2.4.2) | `annotation` passes the short `pd10140` exclusion list without a specific content check. Validate callouts separately. Shape changes belong to rendering. |
| State and auxiliary units (§3.5.1) | `pd10129` counts states below AND ports and tolerates two occurrences. Check named state variables on each stateful EPN, shared state definitions and duplicate information units. |
| Flux and phenotype (§§2.6.6, 3.5.2) | `pd10102` and `pd10105` allow phenotype ports. Check modulation of phenotypes, both process sides, reversibility and association/dissociation stoichiometry. `pd10133` checks outgoing targets only. Check repeated consumption sources too. The tests in `pd10134` and `pd10135` are constant true. Distinguish machine-checkable cardinality consistency from biochemical balance. |

### Activity Flow and Entity Relationship

- **AF**. `af10104` excludes annotation (§2.5) and accepts legacy perturbation.
  `af10109` rejects operator origins described in §2.8.5. Reconcile this with the
  incidence table in §3.3.1 before changing the predicate. `af10113` accepts a
  bare submap (§2.8.6). Check operator inputs and outputs beyond NOT, and limit
  each biological activity to one information unit (§3.3.3).
- **ER**. `er10107` omits absolute inhibition from the relationship targets
  (§§2.2.3, 3.3.1). `er10109` constrains only the target of a logic arc (§2.2.4).
  `er20001` checks the circle's parent but cannot ensure one circle per interaction
  group (ML §2.15). Check state name uniqueness, outcome use including direct
  connections, cis/trans placement and repeated-participant cardinality (§3.3.2).
- **All languages**. `00001` checks IDs and `00002` checks target existence.
  Neither ensures that both endpoints are appropriate glyphs or ports. Test
  unresolved sources and references to other element kinds. Pair each proposed
  change with positive and negative fixtures for the relevant language version.

## Integration decision

Keep the [vendored rules](https://github.com/matthiaskoenig/libsbgnpy/blob/develop/src/libsbgnpy/schema/README.md)
aligned with upstream. Revisit default validation after an upstream release when
complete maps pass, invalid examples fail consistently across implementations,
and callers can distinguish recommendations from errors. Keep illustrative
fragments in their own test category. A clean run on the cards alone would
not establish semantic coverage.
