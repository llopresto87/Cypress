# Baseline of a recorded plant workload, for the first paired measurement of 9.2

Recorded 2026-12-04 from 71 session trajectories of a plant grown before `cycle.py`
and `brief.py` existed. It is a baseline, not a comparison: no run of 9.2 on an
equivalent workload exists yet. Every figure comes from a regex read of the
Python the agents ran (reads, writes and searches are not typed events), so reads
are undercounts and the reopen split is approximate. The `docs/skills/lever-trial.md`
method applies when a paired run is made; nothing here replaces it.

| Measure | Baseline |
|---|---|
| Model calls per spawn, mean / median / max | implementer 182/80/742, tester 113/62/574, reviewer 68/57/140, security 106/106/164, architect 412 (one spawn) |
| File reads that reopened an unchanged file, of 1818 resolved reads | 479 (288 region unknown, 102 same region, 89 different region); 10 were needed before an edit |
| Searches before the first edit, median | implementer 13, tester 12 |
| `spec-lint.py --slice` calls | 2 (specs read whole or re-found by heading outline) |
| Tester amendment messages, about 37 | unresolved design 15, wrong test instrument 6, duplicate ownership 6, requirement change 4, pinned detail 3, shared value misclassified 3 |
| Architect messages after implementation began | 70, of which 40 ruling passes; about 16 on interface shapes |
| Identical gate commands re-run on an unchanged tree | not determinable |
| `record-review` and `cycle.py record-*` calls | 0 (the tools were absent) |

To pair it: run the same plan on 9.2, then read the same measures from that run's
spawn log, token ledger (`brief.py --log --per-increment`) and host transcript,
and report first-review findings with escaped defects beside them. A reduction in
calls counts only where acceptance, the review findings found and the evidence
recorded are no weaker.
