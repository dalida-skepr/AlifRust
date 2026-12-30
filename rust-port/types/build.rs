fn main() {
    // Rebuild when any source changes: cargo misses plain edits often enough that a stale
    // archive measured as a success three times in one day.
    println!("cargo:rerun-if-changed=src");
}
