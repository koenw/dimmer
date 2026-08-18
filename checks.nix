{ pkgs, lib, naersk }:
let
  naersk' = pkgs.callPackage naersk {};
in naersk'.buildPackage {
  name = "dimmer-checks";
  src = ./.;
  nativeBuildInputs = with pkgs; [ pkg-config udev.dev ];
  buildInputs = with pkgs; [ dbus ];
  buildPhase = '''';
  fixupPhase = ''
    # Make sure we fail on all warnings, including Clippy lints
    export RUSTFLAGS="-Dwarnings"
    cargo check --no-default-features
    cargo fmt --check
    cargo clippy --no-deps
    cargo test
  '';
}
