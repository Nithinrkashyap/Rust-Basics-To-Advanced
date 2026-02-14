fn main() {
    cc::Build::new()
        .file("../c_reverse/Reverse.c")
        .compile("reverse");
}
