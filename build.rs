fn main() {
    println!("cargo:rerun-if-changed=src");
    cc::Build::new()
        .include("src")
        .std("c11")
        .files(["src/parser.c", "src/scanner.c"])
        .compile("tree-sitter-blood");
}
