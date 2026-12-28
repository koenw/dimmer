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
    nativeBuildInputs = with pkgs; [pkg-config udev.dev llvmPackages.stdenv];
    buildInputs = with pkgs; [clippy dbus.dev llvmPackages.stdenv ddcutil];
    checkPhase = ''
      # Make sure we fail on all warnings, including Clippy lints
      export RUSTFLAGS="-Dwarnings"
      cargo check --no-default-features --offline
      cargo clippy --no-deps --offline
      cargo test --offline
    '';
    LIBCLANG_PATH = "${lib.makeLibraryPath [pkgs.llvmPackages.libclang.lib]}";
    BINDGEN_EXTRA_CLANG_ARGS = "-I${pkgs.libc.dev}/include";
  }
