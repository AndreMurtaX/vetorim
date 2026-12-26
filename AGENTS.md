# The Vetorim Project

These instructions apply to the entire repository. Resolve paths from this directory.

## Language policy

Use English for all project content. This is a standing maintainer instruction. It applies to documentation, architecture decisions, logs, review verdicts, code comments, identifiers, function and test names, diagnostics, product and CLI strings, examples, sample object IDs, RAG material, commit messages, branch names, issues, pull requests and release notes.

Only direct interactive conversations with the maintainer in chat, the terminal or a CLI may use Portuguese. Write the repository record of any such discussion in English. Do not translate user-authored project data or break existing serialized identifiers. Preserve historical commits and upstream names.

## Start each session

1. Read [vetorim.md](vetorim.md), [architecture](docs/architecture.md), [development log](docs/development.md) and any instructions in the directories you will change.
2. Check the workspace and the latest verification report. Avoid concurrent edits. Reconcile discrepancies between code and documentation before making changes.
3. Follow the current request. The continuous development objective authorizes work on the next eligible increment after the current one passes both independent reviews. A proposed feature alone is not approval to implement it.

## Development

- Focus on desktop. Prioritize Windows for implementation and verification, followed by macOS, Debian and Ubuntu. Defer mobile work. Maintain the V06 browser export alongside native playback. Keep web and native semantics aligned. Do not claim support on the basis of a cross-check alone.

- Use Vetorim for the product and the `vetorim-` prefix for Cargo packages. Keep paths portable.
- Preserve existing work, local drafts and recovery data. Keep changes scoped. The maintainer authorizes routine publication of reviewed, passing Vetorim updates to AndreMurtaX/vetorim on main when warranted. Verify the destination and source inventory, preserve remote history and exclude local data and unfinished work. Never force push. Do not incur costs without authorization.
- Respect decisions V01–V07, especially the boundaries between Studio, Player and runtime and between compiler, bytecode and VM. Document trade-offs before treating an open interface as stable.
- For scene authoring, use the [authoring guide](docs/rag/guide.md) and examples. Validate source JSON with `vetorim-cli check`. When the format changes, update examples, guide and corpus. Run `python -B docs/rag/search.py --jsonl docs/rag/vetorim-v1.jsonl`.
- Prefer focused, fast tests. Use `cargo test --locked --workspace --lib --bins --tests` for the quick suite. Run `python -B tests/validate.py` for the full local checks and activity report. Avoid long tests without a specific hypothesis.

## Review and handoff

- Follow the two-reviewer protocol in the development log. Record acceptance criteria, failures, fixes, evidence, limitations and any action required of the maintainer. Keep the summary current for Status.cmd. Include the next concrete task and whether a maintainer response is required. At resumption check actual files, worker reports and the latest review evidence before proceeding. Continue an active goal after both approvals without waiting for a routine reply. Never infer an active agent solely from a recent log entry or launch a second worker to duplicate ongoing development.
- Update the architecture document alongside changes to decisions or implementation. Preserve decision IDs. Record rationale, consequences and superseded decisions.
- Check affected packages, links, examples and the English language policy. Report what changed, what ran and what remains unverified. Do not claim platform support without evidence.
