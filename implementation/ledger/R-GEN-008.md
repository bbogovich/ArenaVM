---
requirement: R-GEN-008
title: A background run leaves the screen and the pointer alone
status: implemented
version: 0.5.0
date: 2026-12-28
issue: 36
---

# R-GEN-008 — A background run leaves the screen and the pointer alone

<!-- written by `vio-docs ledger record`; never edit -->

| Version | Date | Status | Issue | Change in the code | Pages |
|---|---|---|---|---|---|
| 0.5.0 | 2026-12-28 | implemented | #36 | Every pointer call goes through src/background.rs, which does nothing in a background run; a test finds calls made elsewhere | [Testing](../narrative/testing.md), [Platform layer](../narrative/architecture/platform.md), [Code map](../narrative/code-map.md) |
