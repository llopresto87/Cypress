---
name: judge-a-speedup-by-ab
description: Decide by measurement whether a change made something faster, with a rule written first, an A/A noise floor, proof of what ran, interleaved arms, output checks and a verdict that can say no measured difference. Invoke when a speed-up, a tuning knob or a performance claim has to be accepted or refused.
id: skill.judge-a-speedup-by-ab
tier: 2
kind: skill
title: judge-a-speedup-by-ab, an A/B measurement that can refuse a speed-up
owns:
  - judge-a-speedup-by-ab.adoption-rule
  - judge-a-speedup-by-ab.noise-floor
  - judge-a-speedup-by-ab.proof-of-what-ran
  - judge-a-speedup-by-ab.verdict
requires:
load_when:
  - "is this change actually faster, benchmark it against the current build"
  - "A/B the optimisation before adopting it"
  - "the speed-up is within noise, the benchmark numbers move between runs"
  - "try the tuning knob before writing new code"
prevents: A speed-up is adopted on one run per side, on a binary that never loaded, on an arm that was faster because its output was wrong, or on a gap smaller than the drift of the machine it was measured on.
est_tokens: 1428
---

# Suggested skill: judge-a-speedup-by-ab

> Optional procedure for accepting or refusing a claim that a change is
> faster. It covers measuring and judging only. **Composes**
> `protocols/verify.md` (the criterion is written before the measurement, the
> positive control) by reference.

**Instantiate by supplying:** `<A>` (what runs today), `<B>` (the candidate),
`<workload>`, `<metric>` and `<guard-metrics>` (what must not get worse:
quality, memory headroom, stalls), and `<device>` (the machine or link the
result depends on).

## When to apply

- A patch, build flag, setting or hardware change is claimed to be faster.
- Numbers for the same build move between runs and a decision rests on them.

Start from "no measured difference"; the runs have to move you off it.

## 1. Write the adoption rule first

Replaces choosing the threshold after seeing the numbers. Name `<metric>`,
`<guard-metrics>`, and what counts as a gain, a loss and no measured
difference.

## 2. Sweep the knobs that already exist

Replaces writing code for a setting the program already has. Read the default
and the accepted range where the value is read. Prove the knob took effect: an
absurd value must visibly regress, because a clamped value or one read once at
start-up silently stays as it was. Record the sweeps that showed nothing.

## 3. Make the two sides comparable, then run A against A

Replaces comparing a packaged build with a local one.

- When `<A>` is a packaged build, build a private twin from the package recipe
  and the packager's exported flags, and compare the effective compile options
  after configure. Show twin and package within noise of each other. A debug
  build is never a side.
- Run one build against itself. The spread is the noise floor of each metric;
  never import a floor from another machine or workload.

## 4. Prove what ran

Replaces trusting the installer's success line. Record a build id for each
side and read the load proof from the running process (on Linux,
`/proc/<pid>/exe`, `maps` and `environ`). Two builds can report one version
string, and a package rebuild silently replaces side A.

## 5. Hold the workload and check each arm's output

Replaces timing whatever arrives. Replay the same inputs. Compare each arm's
output against the difference between two base runs: a broken arm is often the
faster one, and a replayed capture whose layout a flag changes may render
nothing useful while still producing a time.

## 6. Run interleaved, one change at a time

Replaces all of A, then all of B.

- Order the runs A B B A and discard warm-up and the first run after idle.
- Put every already accepted change in both arms. Test one change per
  comparison, with one measuring tool for both arms.
- Never add two measured gains: the sum needs its own arm.
- No profiler, tracer or verbose logging in a timed run.
- A shared `<device>` is a shared write set: a timed run holds an exclusive
  lock (`flock -x`), untimed heavy jobs a shared one (`flock -s`).

## 7. Record the environment before and after each series

Replaces assuming the machine stayed still. Check what applies, and void only
the series a failed check touches:

- clock or power state and its cap: at the cap, run time follows the clock,
  so compare the two before crediting the change;
- the host did not sleep (hold a wake assertion; a jump between wall clock and
  monotonic clock voids the series);
- the negotiated link speed, which can drop with no error;
- the route really crosses the device under test (`route -n get <target>` or
  `ip route get <target>`);
- loggers on the device under test are off.

## 8. Judge

Replaces reading the best run.

- **Gain** only when every repeat of `<B>` beats its same-window control and
  the gap exceeds both the spread within an arm and the drift between the
  controls, with no guard metric lost.
- One run per arm is **unsupported**. Anything else that is not a loss is
  **no measured difference**.
- Report the run count, the spread per arm, the interval measured, and the
  mean plus percentile lows with the method used to compute them, never a
  minimum. List what was not held or not measured.
- A profile share, an instruction count or a microbenchmark is a ceiling on
  the gain, not the gain.

## 9. Keep the record

Replaces a summary in a conversation. Keep the raw logs, a conditions file
(build ids, load proof, power state, cache state, environment, input range,
run order) and the results that were reverted, so a reverted idea is not tried
again blind.

## Reference files

- `protocols/verify.md`
