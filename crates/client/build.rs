fn main() {
    println!("cargo:rerun-if-changed=film");
    cc::Build::new().file("film/film.c").opt_level(3).warnings(false).compile("film");
}
