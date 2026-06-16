{
  description = "Dim (or brighten) your screen";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    fenix.url = "github:nix-community/fenix";
    naersk.url = "github:nix-community/naersk";
  };

  outputs = { self, nixpkgs, fenix, naersk, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs {
          inherit system;
        };

        toolchainStatic = with fenix.packages.${system}; combine [
          complete.rustc
          complete.cargo
          targets.x86_64-unknown-linux-musl.latest.rust-std
        ];

        toolchainDev = with fenix.packages.${system}; combine [
          complete.rustc
          complete.cargo
          complete.rustfmt
          complete.clippy
        ];

        naersk' = pkgs.callPackage naersk {};

        naerskStatic = naersk.lib.${system}.override {
          cargo = toolchainStatic;
          rustc = toolchainStatic;
        };

        naerskDev = naersk.lib.${system}.override {
          cargo = toolchainDev;
          rustc = toolchainDev;
        };

        dimmer = naersk'.buildPackage {
          name = "dimmer";
          src = ./.;
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs; [ dbus.dev ];
          fixupPhase = ''
            mkdir -p $out/usr/share/man
            # Install man pages
            while read file; do
              test -f "$file" && cp "$file" $out/usr/share/man/
            done <<< $(${pkgs.findutils}/bin/find target -type f -name '*.1')
            ${pkgs.findutils}/bin/find target -type f -name '*.1' -exec cp {} $out/user/share/man/ \;
          '';
        };

        dimmer-static = naerskStatic.buildPackage {
          name = "dimmer-static";
          src = ./.;
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs; [ pkgsStatic.dbus ];
          fixupPhase = ''
            mkdir -p $out/usr/share/man
            # Install man pages
            while read file; do
              test -f "$file" && cp "$file" $out/usr/share/man/
            done <<< $(${pkgs.findutils}/bin/find target -type f -name '*.1')
            ${pkgs.findutils}/bin/find target -type f -name '*.1' -exec cp {} $out/user/share/man/ \;
          '';

          CARGO_BUILD_TARGET = "x86_64-unknown-linux-musl";
          CARGO_BUILD_RUSTFLAGS = "-C target-feature=+crt-static";
          CC_x86_64-unknown-linux-musl = with pkgs.pkgsStatic.stdenv; "${cc}/bin/${cc.targetPrefix}gcc";
          CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = with pkgs.pkgsStatic.stdenv; "${cc}/bin/${cc.targetPrefix}gcc";
        };

        check-all = naerskDev.buildPackage {
          name = "check-all";
          src = ./.;
          nativeBuildInputs = with pkgs; [ pkg-config ];
          buildInputs = with pkgs; [ dbus.dev ];
          fixupPhase = ''
            # Make sure we fail on all warnings, including Clippy lints
            export RUSTFLAGS="-Dwarnings"
            cargo fmt --check
            cargo clippy --no-deps
            cargo test
          '';
        };
      in with pkgs; {
        devShells.default = mkShell {
          inputsFrom = [ dimmer ];
          buildInputs = [
            toolchainDev
          ];
          shellHook = ''
            user_shell=$(getent passwd "$(whoami)" |cut -d: -f 7)
            exec "$user_shell"
          '';
        };

        packages = {
          default = dimmer;
          static = dimmer-static;
        };

        checks = {
          default = check-all;
        };
      }
    );
}
