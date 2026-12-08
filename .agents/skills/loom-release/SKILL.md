---
name: loom-release
description: Work out how a project releases and which version comes next, record the method in a release guide, and perform a release. Use when the user wants to release, publish, tag or version the project, asks what the next version should be, or wants alpha, beta or rc versions.
license: MIT
metadata:
  internal: true
---

# loom-release

Chat in the user's language; the release guide, the changelog and commit messages are English. No other
loom skill releases.

A version number or a plain request to release is a release run. Anything else is a plan run, and so is a
question, even one that names a version.

In either run, the finish mode is the line `Finish mode:` in the loom block of `AGENTS.md`,
`commit-branch` when missing. It is `do-nothing`, `commit-branch` or `commit-branch-merge`; any other
value stops the run before anything is written: name it and ask.

## Plan run

### 1. Find the guide

The guide is `docs/RELEASE.md`. When the repository already has a release document, such as
`RELEASING.md` or a release section of its contributing file, it is the guide; create no second file.

The guide outranks every default below. The owner changes the scheme or the steps by editing it.

### 2. Read the project

- CI workflows, and what triggers each one: a pushed tag, a merge, a button.
- Release tools and their settings, such as semantic-release, changesets, release-please, goreleaser or
  cargo-release.
- Manifests and every other place that holds a version; build and packaging scripts.
- Tags, the changelog, and what the README says about the state of the project.

List packages that carry their own versions separately.

### 3. Write the guide when there is none

Write `docs/RELEASE.md` from `templates/release.md` beside this file. Describe what the project does
today, not a method it could adopt. Mark a line that no evidence supports as `assumed`. Commit that file
alone as `docs: add the release guide`, except under `do-nothing`.

Change an existing guide only when the user asks. Where it disagrees with what the project does, say so.
Change no other file.

### 4. Recommend the next version

The baseline is the latest tag in the guide's format; without one, the commit that last set the version;
without that, there is no release yet. Read the changes since the baseline from the commits, the
Unreleased part of the changelog and the reports of closed work items, and read the diff when a subject
is unclear.

Show the changes that decide the number, each marked breaking, feature, fix or other. Then give one
recommended version with its reason. When every change is other, say that nothing needs releasing.

Say how that version would ship here, from the guide.

## Version rules

Use Semantic Versioning 2.0.0 unless the guide or a consistent existing scheme says otherwise. Keep such
a scheme; do not renumber a project.

- From 1.0.0 on, breaking raises major, a feature minor, a fix patch.
- Below 1.0.0 a breaking change and a feature raise minor, and a fix raises patch.
- 1.0.0 is the owner's declaration of stability. Say what suggests it, and never bump to it on your own.
- A first version is `0.1.0-alpha.1` when the project shows early signs, otherwise `0.1.0`. It is
  `1.0.0` only when the owner calls the project stable.

### Young projects

A project with no stable release shows early signs when it has no release yet, when its documents call it
experimental, alpha, preview or not ready for production, or when it has breaking changes in recent
history. Recommend a pre-release then, written as `-alpha.N` and so on:

| Stage | Fits when |
|---|---|
| `alpha` | features and formats still change |
| `beta` | features are settled and other people try it |
| `rc` | only fixes are expected before the stable version |

Within a stage the number N counts up. Moving to another stage or to a stable version is the owner's
call: say what suggests it. A project that has a stable release gets a pre-release only when the user
asks or the guide says so.

## Release run

1. Before writing anything, stop and give the reason unless the checkout is on the default branch, with no
   uncommitted changes. The default branch is the one the remote's head names, otherwise the only local
   `main` or `master`; ask when it is neither or both. With a remote, fetch it and its tags first, and stop
   when the fetch fails or the default branch is behind its remote.
2. Without a guide, do steps 1 to 3 of the plan run; the guide written here does not count as an
   uncommitted change. When the request named no version, work it out as step 4 of the plan run does and
   say which one you will release. When nothing needs releasing, say so and stop.
3. Stop and give the reason unless the version is newer than the last one, its tag is unused and the
   guide's check passes. When the guide names no check, say so and go on. A release is unfinished, not new,
   when the tag of the requested version points at the checked-out commit, or, where there are no tags,
   that commit is the version's release commit. Then run the check and the guide's steps on this machine
   again, keep the commit and the tag, and go on at step 5 with only the outward steps not yet done.
4. Write the version into every place the guide lists, and move the Unreleased entries of the changelog
   under the version and today's date. Commit in the repository's message style, or as
   `chore(release): <version>`. Run the guide's steps on this machine, then create an annotated tag in
   the guide's format, or none when the guide says no tags. When the build reads its version from the tag,
   create the tag before those steps.
5. List every step that leaves this machine: a push, a registry publish, a hosted release, an upload.
   Say which of them cannot be undone and which CI jobs a pushed tag starts, then ask. Run only what the
   user says yes to.

A release tool does its own part: do not edit by hand what it owns, and where it or CI makes the commit
or the tag, make none yourself. A command that pushes, publishes or uploads belongs to step 5, wherever
the guide lists it and whatever tool runs it. Run a tool in step 4 only with options that keep it on this
machine; when it has none, it runs in step 5. A failed step stops the run; say what was done and how to
undo it.

Under `do-nothing`, edit only: after step 3, write the version and the changelog and stop there. Make no
commit and no tag, run no command of the guide's steps on this machine or of those that leave it, and
print the commands that remain.

## Next step

End with one recommended command and at most two alternatives, each on its own line in a code block
and written for the harness in use: `/name` in Claude Code, `$name` in Codex, `@name` in OpenCode.
Start none of them yourself.

After a plan run that found something to release, recommend `loom-release <version>` with the version
filled in, and give the same command with another fitting version as an alternative. Otherwise recommend
`loom-guide`.
