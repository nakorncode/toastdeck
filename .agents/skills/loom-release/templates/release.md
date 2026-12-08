# Releasing

How this project is released. `loom-release` follows this file, so edit it to change the method.

## Scheme

<Semantic Versioning 2.0.0, or the scheme in use, with any rule of this project's own.>

## Stage

<alpha, beta, rc or stable, and what has to be true before the next stage.>

## Version lives in

<Every file and field that holds the version, or that a tool writes it.>

## Changelog

<The file and its format, or the tool that writes release notes, or none.>

## Tag

<The tag format, such as v1.2.3, or no tags.>

## Steps on this machine

<The commands to build and package, in order, or the release tool to run.>

## Steps that leave this machine

<Push, registry publish, hosted release or upload, in order, and what CI does after a push.>

## Check

<The command that must pass before a release.>

## Undo

<How to take back a release before and after it leaves the machine, and what cannot be undone.>
