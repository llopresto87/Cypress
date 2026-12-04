## 9.1.0 — do each increment once (2026-12-04)

On a grown plant after its graft to 8.9.0, workers carried 86% of the cost, a
third of all spawns were rework (test amendments, fix rounds and their
re-checks), and thirteen more were rulings on questions raised after the tests
and code had started. The owner's plan of 2026-12-04
(`docs/plans/plan-9.1-worker-economy.md`) answers with design done before the
code, so the tester and the implementer build from one reading. A
devil's-advocate press of that plan changed its design before any code (its
Part H). Nothing here is measured yet.

### What changed

- **The build sheet** (`specify.build-sheet`). A plan whose §0 carries `Build
  sheets: from N` holds a consequential increment, and a RED whose GREEN goes to
  another worker, until its authored sheet is complete: the interfaces the spec
  fixes, the callees, each shared value with its owner and class, a pointer to
  the §6 row or ADR of each decision, the visual direction, and the acceptance
  checks. `cycle.py sheet N` prints the contracts to slice, the change map, the
  evidence and the gate at brief time and never stores them; `--init` writes the
  skeleton. The architect spawn before a cycle completes its sheets. A new plan
  carries the floor; an existing plan is unchanged until it adds the line.
- **One quiet gate call.** `cycle.py gate N` runs the row's gate, prints one line
  with its counts, fails a run that collected no test, and names each failure as
  an assertion or an error with the log's path.
- **The author's precheck.** `cycle.py precheck N` runs the gate, names every
  changed file the row does not, and lists the sheet's acceptance items for the
  handback. The reviewer treats it as the author's claim, reads the contracts from
  the spec itself, and says whether the sheet was faithful.
- **Shared values.** A test pins a value the contract fixes from the spec's §8
  cases and asserts behavior for a value the contract leaves free, so a changed
  value is not a test amendment.
- **Records that read per increment.** In a governed plan a tester, implementer,
  reviewer or security brief names its increments (or says why it spans none),
  and `brief.py --log --per-increment` sums spawns, rework and tokens by
  increment.
- **Fewer spawns no rule owes.** A tester brief for increments that owe no tester
  is refused without `--tester-reason`, and `cycle.py --next` proposes the merged
  spawn for them.

### Not done, and not measured

The fix round by the original author was dropped after the press: a cold
continuation costs more than a fresh fixer. The measurement is the plant's next
spec after a graft to 9.1.0, read per increment with the new records, against
the post-graft baseline in the plan's Part B, under the quality margins of its
Part A.
