# Eval loop: where the time goes (baseline before the port)

Measured on the C++ interpreter, `linuxBuild/build/alif`, best of 3, same machine,
after the codegen stage closed. This is the number the Rust eval loop has to match.

## Total run time (six benchmarks)

| file | best ms | last line of output |
|---|---|---|
| b1_nested.alif | 721.6 | 1347257741 |
| b2_sort.alif | 1425.5 | 31950-2147465837 |
| b3_queens.alif | 824.8 | 2680 |
| b4_graph.alif | 774.5 | 1520000 |
| b5_hash.alif | 859.6 | 40000 |
| b6_matmul.alif | 926.1 | 0 |

Total 5,532.1 ms. Parse+compile of the same six is 0.744 ms (see
`benchmarks/codegen/codebench.cpp`), so **99.99% of the time is execution**.

## Opcode histogram

Method: a temporary counter in the `DISPATCH()` macro (`AlifEvalMacros.h`) counting
`opcode & 0xFF`, dumped with `atexit`. Reverted after measuring; reproduce by
re-applying the same two-line patch if the numbers need refreshing.

**1,049,902,656 opcodes** executed across the six benchmarks in 5.53 s, which is
**~190 million opcodes/second** on this machine.

| id | opcode | count | share |
|---|---|---|---|
| 84 | LOAD_FAST_LOAD_FAST | 140,571,633 | 13.4% |
| 81 | LOAD_FAST | 139,838,658 | 13.3% |
| 2 | BINARY_SUBSCR | 111,051,853 | 10.6% |
| 107 | STORE_FAST | 97,584,143 | 9.3% |
| 89 | LOAD_SMALL_INT | 69,639,797 | 6.6% |
| 72 | JUMP_BACKWARD | 69,189,690 | 6.6% |
| 151 | BINARY_OP_ADD_INT | 62,676,852 | 6.0% |
| 95 | POP_JUMP_IF_FALSE | 56,662,163 | 5.4% |
| 67 | FOR_ITER | 55,355,535 | 5.3% |
| 54 | COMPARE_OP | 53,700,962 | 5.1% |
| 156 | BINARY_OP_SUBTRACT_INT | 42,111,735 | 4.0% |
| 154 | BINARY_OP_MULTIPLY_INT | 31,103,486 | 3.0% |

The top 12 opcodes are **88.5%** of all dispatches. The loop is dominated by local
variable traffic (LOAD_FAST + LOAD_FAST_LOAD_FAST + STORE_FAST = 35.0%), subscripting
(10.6%), control flow (JUMP_BACKWARD + POP_JUMP_IF_FALSE + FOR_ITER + COMPARE_OP =
22.4%) and small-int arithmetic (13.0%).

## What this means for the port

The Rust eval loop has to be fast on exactly these paths, and a slow port will show up
first on b2_sort (319M opcodes, the longest run) and b6_matmul (205M). Anything that
adds an allocation or a bounds check to LOAD_FAST / STORE_FAST / BINARY_SUBSCR will
cost more than the rest combined.
