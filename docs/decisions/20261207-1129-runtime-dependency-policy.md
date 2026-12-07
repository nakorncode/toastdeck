---
id: 20261207-1129-runtime-dependency-policy
status: in-force
superseded_by: none
created: 2026-12-07T11:29:40+07:00
work_item: 20261207-1129-rust-project-skeleton
---

# The runtime depends on the windows crate only

## Decision

The `toastdeck` executable has one runtime dependency, the `windows` crate, with only the features it uses. Every other need is met with the standard library or a small module in this repository. Build-time and development-time tools are separate: a build dependency is allowed when it is needed to produce the executable (for example an icon embedder), and CI may use hosted actions pinned to a major version.

## Why

The app must be light and easy to audit. The `windows` crate is Microsoft's own binding and is needed for every Win32 and WinRT call. Libraries for JSON, registry access and numerics would each add a tree of crates for work that a few dozen lines cover.

## Consequences

- A change that adds a runtime dependency must give its reason in the work item that adds it, and replace this record.
- Settings use a small own text format, not JSON.
- Registry access goes through the `windows` crate.
