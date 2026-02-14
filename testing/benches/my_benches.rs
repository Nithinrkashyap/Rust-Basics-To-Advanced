use criterion::{Criterion, criterion_group, criterion_main};
use testing::add;

fn benchmark_add(c: &mut Criterion) {
    c.bench_function("add 1+2", |b| b.iter(|| add(1, 2)));
}

criterion_group!(benches, benchmark_add);
criterion_main!(benches);
