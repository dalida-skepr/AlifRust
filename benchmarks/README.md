# Alif benchmark suite (baseline on the C++ implementation)

Each program is pure Alif, deterministic, no input and no sleeps, and prints one
checksum line. Run with: `alif <file>` from the built tree
(`linuxBuild/build/alif`).

| program | what it stresses | fixed parameter | baseline mean (3 runs) | RSS |
|---|---|---|---|---|
| b1_nested.alif | nested loops + integer arithmetic (mod/div) | outer 66,000 x inner 200 = 13.2M iterations | 1116 ms | 10.5 MB |
| b2_sort.alif | generated 8,000-element array + insertion sort written in Alif | n = 8,000 (LCG generator, fixed seed) | 1933 ms | 11.0 MB |
| b3_queens.alif | backtracking search (N-Queens, counts solutions) | N = 11 (2680 solutions) | 1015 ms | 11.0 MB |
| b4_graph.alif | BFS + iterative DFS over a generated graph | 4,000 nodes, 6 edges each, 190 rounds | 1018 ms | 11.0 MB |
| b5_hash.alif | dict insert + lookup, string keys | 54 rounds x (40,000 inserts + 40,000 lookups) | 1168 ms | 13.2 MB |
| b6_matmul.alif | matrix multiplication with nested lists | n = 250 (15.6M multiply-adds) | 1266 ms | 14.1 MB |
| b7_create.alif | string creation only (`م"{س}"`), no dict | 54 x 40,000 = 2.16M strings | 278 ms | — |
| b8_dict_insert.alif | dict insert only (b5 without the lookup loop) | 54 x 40,000 inserts | 326 ms | — |
| b9_dict_lookup.alif | dict lookup only (`احضر`, b5 without repeated inserts) | 54 x 40,000 lookups | 451 ms | — |

Measured on the C++ build (alif 5.4.0, g++ 11.4, -O2), 3 runs each, output to
/dev/null, wall clock, RSS from child max RSS. Variance across runs is under 3%
except b2 (1916-1967 ms).

b7/b8/b9 split b5 into its three costs so a change can be attributed instead of
guessed. Always report the same split on the three builds: the plain C++ build,
the same build with the Rust path enabled, and the Rust path plus the change under
test. Numbers for the string slice (27 Dec): b7 278 / 324 / 313, b8 326 / 377 / 384,
b9 451 / 652 / 654, b5 852 / 1078 / 1083. That is how the +26% on b5 was traced to
the eval loop call path (`احضر`: +89% on the lookup part) and not to strings.

Target after porting the hot path to Rust: the same program, same parameters,
under 500 ms.

Notes for whoever runs the comparison later:
- Do not use the shipped examples as benchmarks: شريط_التقدم.alif is 3.6s of
  الوقت.غفوة (sleep) and Statements.alif contains الوقت.غفوة(3), so both measure
  sleeping, not work.
- Keep the parameters identical; every program prints a checksum, so a faster
  run that prints a different value is wrong, not faster.
- Negative list indices wrap around silently (س[-1] is the last element), which
  is why the sort is written as insertion sort with an explicit bound.
