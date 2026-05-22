use criterion::{black_box, criterion_group, criterion_main, Criterion};
use counting::{count_rooms_dfs, count_rooms_bfs};

fn sample_grid(size: usize) -> Vec<Vec<char>> {
    vec![vec!['.'; size]; size]
}

fn bench_dfs(c: &mut Criterion) {
    let grid = sample_grid(300);

    c.bench_function("DFS rooms", |b| {
        b.iter(|| {
            count_rooms_dfs(black_box(&grid));
        });
    });
}

fn bench_bfs(c: &mut Criterion) {
    let grid = sample_grid(300);

    c.bench_function("BFS rooms", |b| {
        b.iter(|| {
            count_rooms_bfs(black_box(&grid));
        });
    });
}

criterion_group!(benches, bench_dfs, bench_bfs);
criterion_main!(benches);