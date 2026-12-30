import subprocess, time, statistics
B = {
 'ref_cpp':  '/tmp/v-rt/linuxBuild/build/alif_cpp',
 'default':  '/workspace/alif/linuxBuild/build/alif-before',
 'rt_off':   '/tmp/v-rt/linuxBuild/build/alif-rt-off',
 'obj_off':  '/tmp/v-rt/linuxBuild/build/alif-obj-off',
}
progs = ['b1_nested','b2_sort','b3_queens','b4_graph','b5_hash','b6_matmul','b11_attr']
rounds = 3
times = {k: {p: [] for p in progs} for k in B}
sums = {k: {} for k in B}
order = list(B)
for r in range(rounds):
    rot = order[r % len(order):] + order[:r % len(order)]
    for p in progs:
        for name in rot:
            t = time.perf_counter()
            out = subprocess.run([B[name], f'benchmarks/{p}.alif'], capture_output=True)
            dt = time.perf_counter() - t
            times[name][p].append(dt)
            sums[name][p] = out.stdout.decode().strip()
print(f"{'program':<11}" + "".join(f"{n:>10}" for n in order) + "   checksum-ok")
bad = 0
for p in progs:
    row = ""
    for n in order:
        row += f"{statistics.median(times[n][p])*1000:10.0f}"
    ok = len({sums[n][p] for n in order}) == 1
    if not ok:
        bad += 1
    print(f"{p:<11}{row}   {'yes' if ok else 'NO'}")
print()
print("ratio to ref_cpp (median of rounds):")
for n in order:
    tot = sum(statistics.median(times[n][p]) for p in progs)
    reft = sum(statistics.median(times['ref_cpp'][p]) for p in progs)
    per = []
    for i in range(rounds):
        a = sum(times[n][p][i] for p in progs); b = sum(times['ref_cpp'][p][i] for p in progs)
        per.append(a/b)
    print(f"  {n:<9} total {tot*1000:7.0f} ms   ratio {tot/reft:.3f}   spread {min(per):.3f}-{max(per):.3f}")
print("checksum mismatches:", bad)
