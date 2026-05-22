use std::io::{self, Read};
use counting::count_rooms_dfs;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut it = input.split_whitespace();

    let n: usize = it.next().unwrap().parse().unwrap();
    let m: usize = it.next().unwrap().parse().unwrap();

    let mut grid = vec![vec![' '; m]; n];

    for i in 0..n {
        let line = it.next().unwrap();
        for (j, ch) in line.chars().enumerate() {
            grid[i][j] = ch;
        }
    }

    let result = count_rooms_dfs(&grid);
    println!("{}", result);
}