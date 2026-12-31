{
  pkgs,
  lib,
  naersk,
}: let
  naersk' = pkgs.callPackage naersk {};
in
  naersk'.buildPackage {
    name = "dimmer";
    src = ./.;
    nativeBuildInputs = with pkgs; [pkg-config udev.dev llvmPackages.stdenv];
    buildInputs = with pkgs; [dbus llvmPackages.stdenv ddcutil];
    fixupPhase = with pkgs; ''
      mkdir -p $out/usr/share/man
      # Install man pages
      ${findutils}/bin/find target -type f -name '*.1' -exec cp {} $out/usr/share/man/ \;
    '';
    LIBCLANG_PATH = "${lib.makeLibraryPath [pkgs.llvmPackages.libclang.lib]}";
    BINDGEN_EXTRA_CLANG_ARGS = "-I${pkgs.libc.dev}/include";
  }
