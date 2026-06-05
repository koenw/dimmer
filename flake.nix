{
  description = "Dim (or brighten) your screen";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rustPlatform = pkgs.makeRustPlatform {
          cargo = pkgs.rust-bin.stable.latest.default;
          rustc = pkgs.rust-bin.stable.latest.default;
        };

        dimmer = rustPlatform.buildRustPackage {
          name = "dimmer";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          nativeBuildInputs = with pkgs; [ pkg-config dbus.dev ];
          buildInputs = with pkgs; [ pkg-config dbus.dev ];
          fixupPhase = ''
            mkdir -p $out/usr/share/man
            # Install man pages
            while read line; do
              cp $line $out/usr/share/man/
            done <<< $(find target -type f -name '*.1')
          '';
        };

        check-all = rustPlatform.buildRustPackage {
          name = "check-all";
          src = ./.;
          nativeBuildInputs = with pkgs; [ pkg-config dbus.dev ];
          buildInputs = with pkgs; [ pkg-config dbus.dev ];
          cargoLock.lockFile = ./Cargo.lock;
          fixupPhase = ''
            # Make sure we fail on all warnings, including Clippy lints
            export RUSTFLAGS="-Dwarnings"
            cargo fmt --check
            cargo clippy --no-deps
            cargo test
          '';
        };
      in
      with pkgs;
      {
        devShells.default = mkShell {
          inputsFrom = [ dimmer ];
          buildInputs = [
            rust-bin.stable.latest.default
          ];
          shellHook = ''
            user_shell=$(getent passwd "$(whoami)" |cut -d: -f 7)
            exec "$user_shell"
          '';
        };

        packages = {
          default = dimmer;
        };

        checks = {
          default = check-all;
        };
      }
    );
}
