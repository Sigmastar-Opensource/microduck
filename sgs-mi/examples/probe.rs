#[cfg(any(feature = "ipu", feature = "media"))]
fn main() {
    let bind_only = std::env::args_os().any(|arg| arg == "--bind-only");
    match sgs_mi::probe(bind_only) {
        Ok(Some(version)) => println!("MI runtime probe passed ({version})"),
        Ok(None) => println!("MI runtime bind passed"),
        Err(error) => {
            eprintln!("MI runtime probe failed: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(not(any(feature = "ipu", feature = "media")))]
fn main() {
    eprintln!("enable the ipu or media feature to run this probe");
    std::process::exit(1);
}
