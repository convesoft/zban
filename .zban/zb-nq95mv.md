---
title: Publish the files that the dry run tested
status: draft
type: task
priority: low
blocked_by:
  - zb-jpa0gf
created_at: 2026-12-27T11:28:03Z
---

A release run builds everything again, although the dry run on the same commit has just built and tested it. Mara's release finds that dry run and publishes its files. That would save about the time of the builds and publish exactly what was tested.

Parked: releases are rare, and the second build is tested as well.

## Done when

- [ ] A real release on a commit with a passed dry run publishes the files of that run, after checking their checksums.
- [ ] Without such a run, or when its files have expired, it builds as today.

## Notes

- See `.github/scripts/release-find-dry-run.sh` in `convesoft/mara`.
