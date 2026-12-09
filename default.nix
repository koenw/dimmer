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
    nativeBuildInputs = with pkgs; [pkg-config udev.dev];
    buildInputs = with pkgs; [dbus];
    fixupPhase = with pkgs; ''
      mkdir -p $out/usr/share/man
      # Install man pages
      ${findutils}/bin/find target -type f -name '*.1' -exec cp {} $out/usr/share/man/ \;
    '';
  }
