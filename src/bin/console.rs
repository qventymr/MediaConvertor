fn main() {
    std::process::exit(mediaconvertor_core::console_entry(
        std::env::args_os().skip(1),
    ));
}
