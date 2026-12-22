---
area: benchmark
paths: [crates/hexward-bench/**]
anchored: false
---

# Benchmark and testing

## Purpose

As a maintainer, I want every guarantee tested and every claim measured, so that Hexward earns trust with evidence.

**Capabilities:** F17

**Milestone:** all

## Requirements

- **BENCH-1:** The Benchmark_Harness MUST implement every correctness property in the design with `proptest`, at least 256 cases each.
  Check: review of task 9.1.
- **BENCH-2:** The Benchmark_Harness MUST include a versioned multi-language fixture corpus.
  Check: review of task 9.1.
- **BENCH-3:** The Benchmark_Harness MUST include a task suite of representative coding tasks with automatic checks, run through a host with and without Hexward, recording task completion, edit failure rate, input, output, and cached tokens, and wall time.
  Check: review of task 9.2.
- **BENCH-4:** When a milestone reaches its exit, the Benchmark_Harness MUST run that milestone's gate and record results against the targets in the roadmap.
  Check: review of tasks 9.4, 15.1, 19.2, 25.1, 28.1, and 33.1.
- **BENCH-5:** The Benchmark_Harness MUST run unit and property tests on every supported platform in continuous integration.
  Check: review of task 1.1.
- **BENCH-6:** The Benchmark_Harness MUST include integration tests against real git repositories and, where available, real hosts.
  Check: review of task 9.3.

## Non-goals

- Claims about saved tokens, failed edits, or loop speed that no benchmark measured.

## Related decisions

- [no-model-calls](../decisions/no-model-calls.md)

## History

- 2026-12-19: first recorded (#214).
- 2026-12-22: the requirements move to sentence case, because Muniment's requirement-areas sets that EARS form (#226); [the old text](https://github.com/vixygrey/hexward-mcp/blob/c62bc5515e7bb4045da46e28cd73b23830f043ef/docs/requirements/benchmark.md).
