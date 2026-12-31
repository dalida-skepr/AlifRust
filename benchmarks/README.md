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

**The table above carries no commit, so it is a historical record and not a
comparison.** Re-measured on 2026-12-28 at main `544eb52b`, both binaries built
from that tree, 5 runs each, best-of and typical shown, output to /dev/null:

| program | C++ reference (`alif-cpp`) | Rust tree build (`alif`) | checksum |
|---|---|---|---|
| b1_nested | 739 ms | 710 ms | 1347257741 (both) |
| b2_sort | 1396 ms | 1250 ms | 31950-2147465837 (both) |
| b3_queens | 774 ms | 835 ms | 2680 (both) |
| b4_graph | 781 ms | 994 ms | 1520000 (both) |
| b5_hash | 882 ms | 1105 ms | 40000 (both) |
| b6_matmul | 945 ms | 825 ms | 0 (both) |

Two facts to keep straight. The checksums are identical on both builds for all
six, which is the invariant: a faster run that prints a different value is wrong,
not faster. The times are 25-35% below the table above on every program, which
means the table was measured on a tree nobody can name - not that the code got
faster in a way anyone proved. A benchmark comparison names the commit of **both**
binaries; one commit is half a provenance.

The port is not uniformly faster: it wins on b1, b2 and b6 (allocation-heavy) and
loses on b3, b4 and b5 (dict lookup, attribute access, graph traversal).

Say it in those words. **"Rust is faster" is false as a general claim.** "Rust is
faster on allocation-heavy workloads and slower on lookup-heavy ones at
`544eb52b`" is true, and it is the form that is actionable: it says where the
Rust side needs work instead of who won.

And do not read today's numbers as an improvement. The old table was 25-35% off
with no commit behind it, so it was never a baseline; these are the first
measurements, not better ones. The invariant that actually gates the port is the
checksum line, and that held on all six for both builds. Times are a separate
question and always were.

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

## Per-instruction cost, Rust loop vs the C++ loop (27 December 2026)

Measured with the loop's own counter: `ALIF_RUST_COUNT=1 ./alif <program>` prints
the executed-opcode histogram on stderr. Instruction counts below are the sum of
that histogram (top twenty opcodes), so they are a floor: instructions executed
inside C++-evaluated frames are not counted. Times are medians of ten interleaved
rounds. Rust binary: `linuxBuild/build/alif`, USE_RUST_LEXER/PARSER/COMPILER/EVAL/CLI
at commit 1690eb62. C++ binary: `linuxBuild/build/alif_cpp`, unchanged since
12:16 the same day.

| program | instructions | Rust ms | C++ ms | Rust ns/instr | C++ ns/instr | gap |
|---|---|---|---|---|---|---|
| b1_nested | 158.9M | 678 | 734 | 4.27 | 4.62 | -0.35 |
| b2_sort | 319.1M | 1141 | 1412 | 3.58 | 4.42 | -0.85 |
| b3_queens | 193.5M | 887 | 776 | 4.58 | 4.01 | +0.57 |
| b4_graph | 121.3M | 1102 | 770 | 9.09 | 6.35 | +2.74 |
| b5_hash | 51.8M | 1104 | 874 | 21.29 | 16.86 | +4.44 |
| b6_matmul | 205.1M | 713 | 938 | 3.48 | 4.57 | -1.10 |

Dispatch alone, priced with a synthetic loop whose body is one cheap instruction
repeated (`دالة ع(): س=0; بينما س < 50000000: س = س + 1`): 450.0M instructions,
Rust best-of-three 1562 ms, C++ 1247 ms, so 3.47 against 2.77 ns per instruction.
The Rust dispatch tax is therefore about 0.70 ns per instruction, not the 2.74 ns
b4 pays: the rest of b4's gap is the handler boundary crossings (BINARY_SUBSCR,
TO_BOOL, BINARY_OP, LOAD_GLOBAL, CALL, LIST_APPEND), where each handler enters C++.

Opcode mix, which is what sent the search to the wrong place first: b4 is 41.5%
stack and local traffic, 31.4% loop and branch control, 11.3% subscript and only
1.9% attribute access, so attribute access is not b4's cost. b5 is 45.9%
LOAD_NAME/STORE_NAME because it runs at module level; b10_dict_func.alif is the
same dict workload inside a function for the case real programs hit: 1.42-1.48x
the C++ over three rounds (826-856 ms against 578-589 ms), worse than the
module-level b5, which is the opposite of what the LOAD_NAME share predicted.

b10 first aborted on opcode 83 (LOAD_FAST_CHECK), which the Rust loop had not
ported; that is ported now. The port has not fixed the reference's own bug there:
`defects/d9_unbound_local_segfault.alif` reads a local that is assigned on one
path only, and the C++ segfaults on it because the UnboundLocalError formatting
is commented out at the LOAD_FAST_CHECK handler in AlifEval.cpp:2189.

## تفكيك كلفة `م"{س}"` (2026-12-31)

`attribution/` فيه ثلاثة برامج بنفس شكل حلقة `b7` تفصل الحلقة عن تنسيق النص عن
تنسيق العدد، مع جدول القياس ومنهجيته وما لا يقيسه: `b7` = 1.68 ليس سببًا واحدًا،
بل حمل حلقة عريانة 1.38× وتنسيق عدد عشري 2.0×، وتنسيق نص 1.22×.
