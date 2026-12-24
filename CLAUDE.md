# prose-gate

See [README.md](README.md) for what prose-gate is. This file covers how to work on it.

## Notes

The notes under `.claude/shared/memory/` come from
[claude-dev](https://github.com/mikemoraned/claude-dev), with its rules and skills. Read the
relevant note before working in its area:

- [`.claude/shared/memory/working-with-claude.md`](.claude/shared/memory/working-with-claude.md) —
  committing only on explicit instruction, staging only the files the work changed, recording each
  step as a tree until it is committed, keeping formatting out of feature commits, tracing a
  repeat to its source before memoising it, keeping an optimisation only once a measurement
  justifies it, committing a spike before removing it, keeping shell plain, and clearing prose
  that states a rejected design
- [`.claude/shared/memory/test-expectations.md`](.claude/shared/memory/test-expectations.md) — a
  test writes its expected values as literals, never through the code's own constants or helpers,
  and names a literal that stands for something in a test-local `const`
- [`.claude/shared/memory/docs-style.md`](.claude/shared/memory/docs-style.md) — reference docs
  are written abstractly and in dry language, a README change cites the sources behind it, and
  another project is linked at its first mention
- [`.claude/shared/memory/open-source-dependencies.md`](.claude/shared/memory/open-source-dependencies.md)
  — prefer community-governed open-source libraries and formats over a vendor's
- [`.claude/shared/memory/python-conventions.md`](.claude/shared/memory/python-conventions.md) —
  keep Python minimal, in a uv project dir, and use polars rather than pandas

A change to `.claude/shared/` gets a commit of its own, which `/claude-dev-push` sends to
claude-dev. Guidance for prose-gate alone goes in `.claude/` outside `shared/`.

## Prose

Any turn that writes or edits prose a human reads starts by invoking both writing skills with the
Skill tool, before the first draft:

- `softaworks-agent-toolkit-writing-clearly-and-concisely`
- `technical-writing`

Prose covers the README, commit messages, comments, and every string in the code that a person
reads, such as an error message or a CLI argument's help. Spelling is British.

## Building and testing

    just build
    just test
