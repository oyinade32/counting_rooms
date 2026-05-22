use std::collections::VecDeque;

pub fn count_rooms_dfs(grid: &Vec<Vec<char>>) -> usize {
    let n = grid.len();
    let m = grid[0].len();

    let mut visited = vec![vec![false; m]; n];
    let mut rooms = 0;

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == '.' && !visited[i][j] {
                rooms += 1;
                dfs(i, j, grid, &mut visited);
            }
        }
    }

    rooms
}

fn dfs(start_i: usize, start_j: usize,
       grid: &Vec<Vec<char>>,
       visited: &mut Vec<Vec<bool>>) {

    let n = grid.len();
    let m = grid[0].len();

    let mut stack = vec![(start_i, start_j)];
    visited[start_i][start_j] = true;

    let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    while let Some((i, j)) = stack.pop() {
        for (di, dj) in directions.iter() {
            let ni = i as isize + di;
            let nj = j as isize + dj;

            if ni >= 0 && nj >= 0 {
                let (ni, nj) = (ni as usize, nj as usize);

                if ni < n
                    && nj < m
                    && grid[ni][nj] == '.'
                    && !visited[ni][nj]
                {
                    visited[ni][nj] = true;
                    stack.push((ni, nj));
                }
            }
        }
    }
}

// ---------------- BFS VERSION ----------------

pub fn count_rooms_bfs(grid: &Vec<Vec<char>>) -> usize {
    let n = grid.len();
    let m = grid[0].len();

    let mut visited = vec![vec![false; m]; n];
    let mut rooms = 0;

    for i in 0..n {
        for j in 0..m {
            if grid[i][j] == '.' && !visited[i][j] {
                rooms += 1;
                bfs(i, j, grid, &mut visited);
            }
        }
    }

    rooms
}

fn bfs(start_i: usize, start_j: usize,
       grid: &Vec<Vec<char>>,
       visited: &mut Vec<Vec<bool>>) {

    let n = grid.len();
    let m = grid[0].len();

    let mut queue = VecDeque::new();
    queue.push_back((start_i, start_j));
    visited[start_i][start_j] = true;

    let directions = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    while let Some((i, j)) = queue.pop_front() {
        for (di, dj) in directions.iter() {
            let ni = i as isize + di;
            let nj = j as isize + dj;

            if ni >= 0 && nj >= 0 {
                let (ni, nj) = (ni as usize, nj as usize);

                if ni < n
                    && nj < m
                    && grid[ni][nj] == '.'
                    && !visited[ni][nj]
                {
                    visited[ni][nj] = true;
                    queue.push_back((ni, nj));
                }
            }
        }
    }
}