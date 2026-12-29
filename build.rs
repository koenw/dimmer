use clap::CommandFactory;

mod cli {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/cli.rs"));
}

fn main() -> std::io::Result<()> {
    println!(
        "cargo::rustc-link-search=/nix/store/05mhbxwjgbfm9jxm578rmjb30qz3kr3k-ddcutil-2.2.7/lib"
    );

    let cmd = cli::Args::command();
    let man = clap_mangen::Man::new(cmd);
    let mut buffer: Vec<u8> = Default::default();
    man.render(&mut buffer)?;

    let out_dir =
        std::path::PathBuf::from(std::env::var_os("OUT_DIR").ok_or(std::io::ErrorKind::NotFound)?);
    std::fs::write(out_dir.join("dimmer.1"), buffer)?;
    Ok(())
}
