#![forbid(unsafe_code)]

fn main() {
    let prog = std::env::args()
        .next()
        .unwrap_or_else(|| "archpath".to_string());
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(sigmaos_archpath::run(&args, &prog));
}
