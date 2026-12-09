{
  pkgs,
  lib,
  naersk,
  fenix,
}: let
  system = pkgs.stdenv.hostPlatform.system;
  arch = lib.head (lib.splitString "-" system);
  target =
    if arch == "aarch64"
    then fenix.packages.${system}.targets.aarch64-unknown-linux-musl.latest.rust-std
    else fenix.packages.${system}.targets.x86_64-unknown-linux-musl.latest.rust-std;
  toolchain = with fenix.packages."${system}";
    combine [
      complete.rustc
      complete.cargo
      target
    ];
  naersk' = naersk.lib.${system}.override {
    cargo = toolchain;
    rustc = toolchain;
  };
in
  naersk'.buildPackage {
    name = "dimmer-static";
    src = ./.;
    nativeBuildInputs = with pkgs; [pkg-config udev.dev];
    buildInputs = with pkgs; [pkgsStatic.dbus];
    fixupPhase = with pkgs; ''
      mkdir -p $out/usr/share/man
      # Install man pages
      ${findutils}/bin/find target -type f -name '*.1' -exec cp {} $out/usr/share/man/ \;
    '';

    CARGO_BUILD_TARGET = "${arch}-unknown-linux-musl";
    CARGO_BUILD_RUSTFLAGS = "-C target-feature=+crt-static";
    "CC_${arch}-unknown-linux-musl" = with pkgs.pkgsStatic.stdenv; "${cc}/bin/${cc.targetPrefix}gcc";
    "CARGO_TARGET_${lib.toUpper arch}_UNKNOWN_LINUX_MUSL_LINKER" = with pkgs.pkgsStatic.stdenv; "${cc}/bin/${cc.targetPrefix}gcc";
  }
