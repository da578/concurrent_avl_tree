# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Placeholder for upcoming features, performance optimizations, or API extensions.

## [0.1.0] - 2026-04-30

### Added
- Lock-free `ConcurrentAVLTree` with `get_value` and `insert_key_value` public API.
- Epoch-based reclamation (`EpochBasedReclamation`, `EpochGuard`) with two-epoch grace period.
- Double-buffered `GenerationalArena` with cache-line alignment and linear allocation.
- Thread-safe `BatchCollector` with key-sorted extraction.
- Strict `rustdoc` compliance across all public items (`## Invariant`, `## Thread Safety`, `## Complexity`, etc.).
- Criterion benchmark suite for arena, EBR, batch, and tree operations.
- Integration & doc tests covering lifecycle, sorting invariants, and error propagation.
- MIT License, CONTRIBUTING, CHANGELOG, and CODE_OF_CONDUCT documentation.
