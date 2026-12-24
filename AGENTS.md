# Project conventions

- Prefer Rust for new tools, generators, benchmark controllers, validation and reporting. Use Rayon for independent CPU work. Respect RAYON_NUM_THREADS or default to the available CPU budget.
- Keep timed trials serial and counterbalanced. Benchmark the actual CPython APIs inside the interpreter. Keep Python glue small and preserve the official pyperformance workloads.
- Keep upstream patches focused and compatible with the target project's language and build. Test baseline and candidate from the same commit with matching build options.
- Preserve historical samples. Write new runs under work/ first, then archive reviewed results in a new directory. Report slowdowns and distinguish a microbenchmark from end-to-end impact.
- Resume performance work from docs/STATUS.md and the linked latest report. Follow the budgets and decision criteria in docs/PLAN.md. Read full logs only to resolve a specific finding.
