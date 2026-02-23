fn main() {
    if let Err(err) = ct::run() {
        eprintln!("{err}");
        std::process::exit(1);
    }
}
