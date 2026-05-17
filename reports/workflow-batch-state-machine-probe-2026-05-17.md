# Workflow-Batch State-Machine Probe

Date: 2026-05-17

## Scope

This probe checks whether workflow-batch should model dependent tool chains as an explicit state machine before anything is promoted into Codex runtime code.

The lab artifact is a deterministic canary, not a runner change:

- Spec: `cases/workflow_batch_state_machine_canary.json`
- Python report: `reports/workflow_batch_state_machine_canary.json`
- Rust report: `reports/workflow_batch_state_machine_canary_rust.json`
- Trace artifact: `reports/workflow_batch_state_machine_trace.json`

## Sources Inspected

- Unity Visual Scripting graph types: https://docs.unity3d.com/Packages/com.unity.visualscripting@1.8/manual/vs-graph-types.html
- Unity Visual Scripting state graphs and transitions: https://docs.unity3d.com/Packages/com.unity.visualscripting@1.5/manual/vs-state.html
- Unity Learn state-machine tutorial: https://learn.unity.com/tutorial/state-machines-in-visual-scripting
- Markov decision process overview: https://en.wikipedia.org/wiki/Markov_decision_process
- Abstract machine overview: https://en.wikipedia.org/wiki/Abstract_machine
- Bohm tree overview: https://en.wikipedia.org/wiki/B%C3%B6hm_tree

## Canary

The canary encodes:

- `current_state` as machine control state.
- `policy` as an observation-sensitive action selector.
- `transition_table` as the deterministic transition relation.
- `total_reward` as a tiny MDP-style cost/reward accumulator.
- `trace` as the externally reviewable execution tree outline.

Observed trace:

```text
cold_start --collect_context--> context_loaded
context_loaded --choose_candidate--> candidate_ready
candidate_ready --run_candidate--> execution_done
execution_done --verify--> verified
verified --finish--> done
```

The canary asserts terminal state `done`, total reward `13`, full transition coverage, and state membership after every transition.

## Findings

The abstract-machine framing is the strongest fit. Workflow-batch already has the necessary pieces: control state, store, ordered transitions, and an execution log. Making those pieces visible in a spec improves debugging without changing the DSL evaluator.

Unity's script-graph/state-graph split is useful as a composition reference: state-local behavior belongs near the state, while transitions remain explicit and reviewable. It is less directly useful for the current textual DSL because workflow-batch needs explicit data flow and machine-readable reports more than visual authoring.

The MDP frame is useful only as a policy vocabulary for choosing among next actions under cost, confidence, or risk. It should not become stochastic or learning-based inside Codex yet; deterministic policies are easier to audit and replay.

Bohm trees are useful as a comparison idea: preserve an observable expansion outline that can be diffed even when internal reductions differ. The lambda-calculus machinery is not a near-term implementation candidate.

## Recommendation

Keep this lab-only for now. The best promotion candidate is not a new Codex runtime abstraction, but a small workflow-batch convention: specs that branch or loop should be able to emit a compact state transition trace alongside the normal JSONL log.

Promote only after one more real Codex workflow-batch case shows that explicit `state + policy + transition_table + trace` makes a failure faster to diagnose than the existing step list.

## Verification

Commands run:

```powershell
python scripts\workflow_batch_tool.py --spec cases\workflow_batch_state_machine_canary.json --report reports\workflow_batch_state_machine_canary.json --log reports\workflow_batch_state_machine_canary.jsonl
cargo run --quiet --release --bin workflow_batch_lab -- --spec cases\workflow_batch_state_machine_canary.json --report reports\workflow_batch_state_machine_canary_rust.json --log reports\workflow_batch_state_machine_canary_rust.jsonl
```

Both runners returned `status: ok`.
