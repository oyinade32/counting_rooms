# Counting Rooms (DFS & BFS in Rust)

## About This Project

This project was built as part of a software development course focused on graph algorithms, Rust programming, and performance analysis.

It solves the classic grid traversal problem using two approaches:
- Depth First Search (DFS)
- Breadth First Search (BFS)

It also includes testing and benchmarking to compare both methods.

---

## Problem Statement

You are given a grid of size n × m where each cell is either:
- '.' → floor (walkable)
- '#' → wall (blocked)

A room is a connected group of '.' cells (connected up, down, left, right).

Your task is to count how many separate rooms exist.

---

## Approach

The grid is treated as a graph:
- Each cell is a node
- Adjacent cells (up, down, left, right) are edges

Every time we find an unvisited '.' cell:
- we start a traversal (DFS or BFS)
- mark all reachable cells as visited
- increase room count by 1

---

## Algorithms Used

### DFS (Depth First Search)
- Uses a stack (iterative approach)
- Goes deep into a path before backtracking
- Memory-efficient for sparse exploration

### BFS (Breadth First Search)
- Uses a queue
- Explores level by level
- More uniform traversal pattern

Both approaches solve the same problem in:

O(n × m)

---

## Example

### Input
5 8  
########  
#..#...#  
####.#.#  
#..#...#  
########  

### Output
3

---

## Project Structure

src/
 ├── main.rs              → handles input/output only (local run)
 └── lib.rs               → DFS and BFS implementations

benches/
 └── benchmark.rs         → performance comparison (DFS vs BFS)

tests/
 └── integration_test.rs  → correctness tests

---

## How to Run

### Run program
cargo run < input.txt

### Example input file
5 8
########
#..#...#
####.#.#
#..#...#
########

### Expected output
3

---

## Testing

cargo test

Tests cover:
- single room case
- multiple disconnected rooms
- empty grid (all walls)
- consistency between DFS and BFS results

---

## Benchmarking

cargo bench

This compares:
- DFS performance
- BFS performance

Both are tested under identical grid conditions to observe real execution differences.

---

## Key Results

From testing and benchmarking:

- DFS and BFS always return the same number of rooms
- Both have the same time complexity: O(n × m)
- DFS is generally slightly faster due to stack-based memory behavior
- BFS uses more memory due to queue expansion

---

## Personal Learning Outcome

Through this project, I learned:
- how to model real-world grid problems as graphs
- how DFS and BFS differ in implementation and performance
- how to structure Rust projects using lib.rs and main.rs separation
- how to write tests and benchmarks for algorithm comparison
- how to prepare code for both competitive programming (CSES) and academic evaluation

---

## Summary

This project demonstrates a complete solution to the Counting Rooms problem using graph traversal techniques, with proper software engineering structure, testing, and performance benchmarking.