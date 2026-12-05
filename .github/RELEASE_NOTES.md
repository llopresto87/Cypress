## 9.2.1 — the conversion tool reads the plan and the plant's engines (2026-12-05)

A plant converted six legacy specs with `spec-convert.py` and was left with 1,044 plan-lint defects and 7 spec-lint shape defects, after dry runs that had said nothing about either. The tool's own spec said a converted spec lints as it did before. That held for the spec lint, and held for the plan lint only until a plan's increments had landed. It never held for a rule the plant had added to its own engine.

### What changed

- Both modes of `tools/spec-convert.py` print a `plan:` line: how many increments of the plant's plan cite a contract the conversion gives the test kind. The plant's grill-lint then asks each to cite its §10 row, and a landed increment is a record that stays as written, so a spec whose increments have landed is converted when it is reopened.
- `--write` runs the plant's `spec-lint.py` and `grill-lint.py` before and after, whatever rules the plant added to them. One that passed before and fails after makes the run exit 3, naming the engine and the backup. The spec stays written, and the tool restores nothing.
- SPEC-0010 gains two contracts, `SPEC_CONVERT_REPORTS_THE_PLAN_IMPACT` and `SPEC_CONVERT_READS_THE_PLANT_ENGINES_AROUND_A_WRITE`, and its failure mode `CONVERTED_SPEC_FAILS_THE_PLANT_LINT` now has a response. Cases X650 and X651 hold them, each seen failing first. `skill-corpus/evidence-first-conversion.md` tells the steward to read the `plan:` line before a write.

### What did not change

No node, agent, protocol or install placement. Graft, grow and harvest are untouched. A plant's own test-mapping rule is not the seed's, and the tool names none; it reads the plant's engines. The independent tester's read of X650 and X651 is open (SPEC-0010 §11).
