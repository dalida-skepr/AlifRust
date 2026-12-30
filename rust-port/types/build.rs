// Cargo does not track the sources of a crate by default: an edit that leaves
// the mtime alone, or a merge that rewrites lib.rs, can leave a stale archive
// and the build links it while reporting success. Declaring the whole source
// directory makes every source change a rebuild input.
fn main() {
    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=build.rs");
}
