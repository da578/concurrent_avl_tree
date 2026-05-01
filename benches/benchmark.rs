//! # Performance Benchmark Suite
//!
//! Evaluates allocation throughput, epoch advancement latency, batch sorting overhead,
//! and concurrent append scalability. Uses Criterion for statistical rigor,
//! HTML report generation, and baseline comparison.
//!
//! ## Execution & Baseline Management
//! Run: `cargo bench --bench benchmark -- --noplot`
//! Save baseline: `cargo bench --bench benchmark -- --save-baseline v0.1.0`
//! Compare against baseline: `cargo bench --bench benchmark -- --baseline v0.1.0`
//! Output location: `target/criterion/`

use concurrent_avl_tree::concurrency::epoch::EpochBasedReclamation;
use concurrent_avl_tree::memory::arena::GenerationalArena;
use concurrent_avl_tree::tree::batch::{BatchCollector, BatchEntry, OperationType};
use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use std::hint::black_box;

/// # Generational Arena Benchmarks
///
/// Measures linear allocation latency, alignment overhead, and buffer swap cost.
fn bench_arena_allocation(c: &mut Criterion) {
    let mut group = c.benchmark_group("generational_arena");
    group.throughput(Throughput::Elements(1));
    group.warm_up_time(std::time::Duration::from_millis(500));
    group.measurement_time(std::time::Duration::from_secs(3));
    group.sample_size(150);

    group.bench_function("allocate_64b", |b| {
        let mut arena = GenerationalArena::<1048576>::new();
        b.iter(|| {
            arena.reset();
            let offset = arena.allocate(black_box(64)).unwrap();
            black_box(offset);
        });
    });

    group.bench_function("allocate_1kb", |b| {
        let mut arena = GenerationalArena::<1048576>::new();
        b.iter(|| {
            arena.reset();
            let offset = arena.allocate(black_box(1024)).unwrap();
            black_box(offset);
        });
    });

    group.bench_function("swap_buffers_full", |b| {
        let mut arena = GenerationalArena::<4096>::new();
        b.iter(|| {
            arena.reset();
            arena.allocate(black_box(128)).unwrap();
            black_box(());
            arena.swap_buffers();
        });
    });

    group.finish();
}

/// # Epoch-Based Reclamation Benchmarks
///
/// Measures RAII guard overhead and grace-period advancement latency.
fn bench_epoch_reclamation(c: &mut Criterion) {
    let mut group = c.benchmark_group("epoch_reclamation");
    group.throughput(Throughput::Elements(1));
    group.warm_up_time(std::time::Duration::from_millis(300));
    group.measurement_time(std::time::Duration::from_secs(2));

    group.bench_function("guard_enter_leave", |b| {
        let reclamation = EpochBasedReclamation::new();
        b.iter(|| {
            let _guard = reclamation.enter_epoch();
            black_box(&reclamation);
        });
    });

    group.bench_function(BenchmarkId::new("advance_with_disposals", 1000), |b| {
        let reclamation = EpochBasedReclamation::new();
        for _ in 0..1000 {
            reclamation.queue_disposal(|| black_box(()));
        }
        b.iter(|| {
            reclamation.advance_epoch();
            reclamation.advance_epoch();
            reclamation.advance_epoch();
        });
    });

    group.finish();
}

/// # Batch Collector Benchmarks
///
/// Measures mutex contention during concurrent append and sorting latency.
fn bench_batch_collector(c: &mut Criterion) {
    let mut group = c.benchmark_group("batch_collector");
    group.throughput(Throughput::Elements(10_000));
    group.measurement_time(std::time::Duration::from_secs(4));

    group.bench_function("extract_and_sort_10k", |b| {
        b.iter(|| {
            let collector = BatchCollector::<i32, i32>::default();
            for i in 0..10_000 {
                collector.append_operation(BatchEntry {
                    operation_type: OperationType::Insert,
                    target_key: 10_000 - i,
                    target_value: Some(i),
                });
            }
            black_box(collector.extract_and_sort());
        });
    });

    group.finish();
}

criterion_group!(benches, bench_arena_allocation, bench_epoch_reclamation, bench_batch_collector);
criterion_main!(benches);
