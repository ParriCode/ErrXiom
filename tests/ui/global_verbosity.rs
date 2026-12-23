fn main() {
    errxiom::configure().verbose(true).apply();
    let _ = errxiom::is_verbose();
}
