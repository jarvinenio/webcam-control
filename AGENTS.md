# Agent instructions

This project is agent-first: keep changes focused, understandable, and independently verifiable.

- Follow the **Plan → Build → Validate → Commit** workflow:
  - **Plan:** Start from a fresh, up-to-date branch from `main`, use a
    `feature/<work-description>` branch, inspect the relevant code and
    documentation, and propose the implementation plan before editing.
  - **Build:** Implement only the approved scope, preserve existing behavior,
    keep documentation such as `AGENTS.md` and `README.md` current, and make
    small, focused commits with concise messages.
  - **Validate:** Run the smallest relevant checks, including
    `./scripts/validate.sh` for repository changes. Report blockers explicitly.
  - **Commit:** Review the diff and commit the completed work. End with a
    concise code-review description covering what changed, why it changed, and
    any important details; ask the user to review and merge the branch into
    `main`.
- Before implementation, propose a plan and wait for the user's approval. Ask before changing architecture, dependencies, behavior, or scope beyond the approved plan.
- Ask the user to select dependency and tool versions; do not assume which releases are current. Commit `Cargo.lock` and use locked dependencies.
- Run `./scripts/validate.sh` for changes. Do not claim validation succeeded if the container runtime or tests failed; report the exact blocker.
- Automated tests must use mocked camera devices and must never modify real hardware. Ask before any hardware test that changes settings.
- Preserve compatibility with modern Linux desktops, including Wayland and KDE. Keep the UI usable with no camera or insufficient device permissions.
- Do not add CI-provider-specific configuration unless requested. Keep the container validation harness usable by any CI provider.
- Do not commit or change unrelated files, secrets, or user configuration.

See `README.md` for the application, architecture, development, and testing instructions.
