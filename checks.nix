{
  pkgs,
  lib,
  naersk,
}: let
  naersk' = pkgs.callPackage naersk {};
in
  naersk'.buildPackage {
    name = "dimmer-checks";
    src = ./.;
    nativeBuildInputs = with pkgs; [pkg-config udev.dev];
    buildInputs = with pkgs; [clippy dbus.dev];
    checkPhase = ''
      # Make sure we fail on all warnings, including Clippy lints
      export RUSTFLAGS="-Dwarnings"
      cargo check --no-default-features --offline
      cargo clippy --no-deps --offline
      cargo test --offline
    '';
  }
