# alani-userspace

Example agents, user applications, and integration examples demonstrating runtime, syscall, cognition, and library use.

| Field | Value |
|---|---|
| Status | Experimental Rust skeleton |
| Tier | MVK required |
| Owner | Userspace team |
| Aliases | None |
| Architectural dependencies | `alani-runtime`, `alani-lib`, `alani-cognition`, `alani-protocol` |

## Quick Start

```bash
cargo fmt -- --check
cargo test --all-features
cargo test --no-default-features
cargo check --no-default-features
cargo clippy --all-features -- -D warnings
```

## Repository Layout

- `src/examples.rs` owns example descriptors, MVK demonstration plans, plan steps, and example registries.
- `src/agents.rs` owns userspace agent manifests, run requests, run records, and the built-in hello agent.
- `src/apps.rs` owns application descriptors, launch plans, arguments, instances, and application registries.
- `src/fixtures.rs` owns host-mode manifest, cognition request, memory sample, audit proof, and protocol fixture records.

## Feature Flags

- `std` is enabled by default for host-mode tests.
- `--no-default-features` builds the library as `no_std`.

## Security And Observability Notes

Userspace demos are planning contracts, not syscall implementations. Security-sensitive operations fail closed through explicit `UserspaceRights`. The MVK demonstration plan covers `sys_info`, `sys_yield`, mock `sys_infer`, and `sys_audit_verify`; cognition and audit steps require matching rights and audit readiness. Public APIs carry `TraceContext`, `DataClass`, and `RedactionState` so examples can propagate observability and redaction metadata without depending on sibling private modules.

## Troubleshooting

- `reserved_bits` means a caller supplied unknown rights, feature, or trace flag bits.
- `access_denied` means a plan, agent, app, or fixture requires rights the caller does not hold.
- `audit_required` means the operation requires audit verification authority and an audit-ready sink.
- `sensitive_data` means a sensitive or secret fixture/output would be exposed without redaction.

Keep public API changes synchronized with `alani-spec/docs/repositories/alani-userspace.md`, Doc 41, Doc 42, and Doc 43.
