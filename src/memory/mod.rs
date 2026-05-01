//! # Memory Management
//!
//! Contains double-buffered generational arena for lock-free version switching.
//! Manages contiguous allocation regions with mandatory cache-line alignment.
//!
//! ## License & Attribution
//! SPDX-License-Identifier: MIT | Author: Dzulkifli Anwar | Version: 0.1.0 | Date: 2026-04-30

pub mod arena;
