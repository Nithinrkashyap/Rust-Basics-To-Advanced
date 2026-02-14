fn main() {
    cc::Build::new()
        .file("../starter/opengl_wrapper_lib/opengl_wrapper_lib.c")
        .include("../starter/opengl_wrapper_lib")
        .compile("opengl_wrapper");
}
