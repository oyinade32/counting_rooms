use counting::{count_rooms_dfs, count_rooms_bfs};

fn build_grid(input: Vec<&str>) -> Vec<Vec<char>> {
    input
        .into_iter()
        .map(|line| line.chars().collect())
        .collect()
}

#[test]
fn test_single_room() {
    let grid = build_grid(vec![
        "....",
        "....",
    ]);

    assert_eq!(count_rooms_dfs(&grid), 1);
    assert_eq!(count_rooms_bfs(&grid), 1);
}

#[test]
fn test_multiple_rooms() {
    let grid = build_grid(vec![
        ".#.",
        "###",
        ".#.",
    ]);

    assert_eq!(count_rooms_dfs(&grid), 4);
    assert_eq!(count_rooms_bfs(&grid), 4);
}

#[test]
fn test_empty_like_walls() {
    let grid = build_grid(vec![
        "###",
        "###",
    ]);

    assert_eq!(count_rooms_dfs(&grid), 0);
    assert_eq!(count_rooms_bfs(&grid), 0);
}

#[test]
fn test_mixed_grid() {
    let grid = build_grid(vec![
        "..##",
        "..##",
        "##..",
        "##..",
    ]);

    assert_eq!(count_rooms_dfs(&grid), 2);
    assert_eq!(count_rooms_bfs(&grid), 2);
}