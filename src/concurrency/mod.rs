//! # Concurrency Primitives
//!
//! Contains epoch-based reclamation and thread synchronization utilities.
//! Provides deferred memory disposal guarantees for lock-free data structures.
//!
//! ## License & Attribution
//! SPDX-License-Identifier: MIT | Author: Dzulkifli Anwar | Version: 0.1.0 | Date: 2026-04-30

pub mod epoch;
