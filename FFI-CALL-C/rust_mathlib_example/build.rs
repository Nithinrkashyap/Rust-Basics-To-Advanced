fn main() {
    cc::Build::new()
        .file("../c_mathlib/mathlib.c")
        .include("../c_mathlib")
        .compile("mathlib");
}
