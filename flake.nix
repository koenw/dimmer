{
  description = "Dim (or brighten) your screen";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix.url = "github:nix-community/fenix";
    naersk.url = "github:nix-community/naersk";
  };

  outputs = { self, nixpkgs, fenix, naersk, ... }:
    let
      supportedSystems = ["x86_64-linux" "aarch64-linux"];

      forAllSystems  = nixpkgs.lib.genAttrs supportedSystems;

      nixpkgsFor = forAllSystems (system: import nixpkgs { inherit system; });

      toolchainStaticFor.x86_64-linux = with nixpkgsFor.x86_64-linux; with fenix.packages.x86_64-linux; combine [
          complete.rustc
          complete.cargo
          targets.x86_64-unknown-linux-musl.latest.rust-std
      ];

      toolchainStaticFor.aarch64-linux = with nixpkgsFor.aarch64-linux; with fenix.packages.aarch64-linux; combine [
          complete.rustc
          complete.cargo
          targets.aarch64-unknown-linux-musl.latest.rust-std
      ];

      toolchainDevFor = forAllSystems (system: with fenix.packages.${system}; combine [
          complete.rustc
          complete.cargo
          complete.rustfmt
          complete.clippy
      ]);

      naerskFor = forAllSystems (system: nixpkgsFor.${system}.callPackage naersk {});

      naerskDevFor = forAllSystems (system: naersk.lib.${system}.override {
        cargo = toolchainDevFor.${system};
        rustc = toolchainDevFor.${system};
      });

      naerskStaticFor = forAllSystems (system: naersk.lib.${system}.override {
        cargo = toolchainStaticFor.${system};
        rustc = toolchainStaticFor.${system};
      });

      dimmerFor = forAllSystems (system: with nixpkgsFor.${system}; naerskFor.${system}.buildPackage {
        name = "dimmer";
        src = ./.;
        nativeBuildInputs = [ pkg-config ];
        buildInputs = [ dbus.dev ];
        fixupPhase = ''
          mkdir -p $out/usr/share/man
          # Install man pages
          ${findutils}/bin/find target -type f -name '*.1' -exec cp {} $out/usr/share/man/ \;
        '';
      });

      dimmer-staticFor.x86_64-linux = with nixpkgsFor.x86_64-linux; naerskStaticFor.x86_64-linux.buildPackage {
        name = "dimmer-static";
        src = ./.;
        nativeBuildInputs = [ pkg-config ];
        buildInputs = [ pkgsStatic.dbus ];
        fixupPhase = ''
          mkdir -p $out/usr/share/man
          # Install man pages
          ${findutils}/bin/find target -type f -name '*.1' -exec cp {} $out/usr/share/man/ \;
        '';

        CARGO_BUILD_TARGET = "x86_64-unknown-linux-musl";
        CARGO_BUILD_RUSTFLAGS = "-C target-feature=+crt-static";
        CC_x86_64-unknown-linux-musl = with pkgs.pkgsStatic.stdenv; "${cc}/bin/${cc.targetPrefix}gcc";
        CARGO_TARGET_X86_64_UNKNOWN_LINUX_MUSL_LINKER = with pkgs.pkgsStatic.stdenv; "${cc}/bin/${cc.targetPrefix}gcc";
      };

      dimmer-staticFor.aarch64-linux = with nixpkgsFor.aarch64-linux; naerskStaticFor.aarch64-linux.buildPackage {
        name = "dimmer-static";
        src = ./.;
        nativeBuildInputs = [ pkg-config ];
        buildInputs = [ pkgsStatic.dbus ];
        fixupPhase = ''
          mkdir -p $out/usr/share/man
          # Install man pages
          ${findutils}/bin/find target -type f -name '*.1' -exec cp {} $out/usr/share/man/ \;
        '';

        CARGO_BUILD_TARGET = "aarch64-unknown-linux-musl";
        CARGO_BUILD_RUSTFLAGS = "-C target-feature=+crt-static";
        CC_aarch64-unknown-linux-musl = with pkgs.pkgsStatic.stdenv; "${cc}/bin/${cc.targetPrefix}gcc";
        CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER = with pkgs.pkgsStatic.stdenv; "${cc}/bin/${cc.targetPrefix}gcc";
      };

      check-all = forAllSystems (system: with nixpkgsFor.${system}; naerskDevFor.${system}.buildPackage {
        name = "check-all";
        src = ./.;
        nativeBuildInputs = [ pkg-config ];
        buildInputs = [ dbus.dev ];
        fixupPhase = ''
          # Make sure we fail on all warnings, including Clippy lints
          export RUSTFLAGS="-Dwarnings"
          cargo check --no-default-features
          cargo fmt --check
          cargo clippy --no-deps
          cargo test
        '';
      });
    in {
      devShells = forAllSystems (system: with nixpkgsFor.${system}; {
        default = mkShell {
          inputsFrom = [ dimmerFor.${system} ];
          buildInputs = [
            toolchainDevFor.${system}
          ];
          env = {
            "LD_LIBRARY_PATH" = "${lib.makeLibraryPath [dbus]}";
          };
          shellHook = ''
            user_shell=$(getent passwd "$(whoami)" |cut -d: -f 7)
            exec "$user_shell"
          '';
        };
      });

      packages = forAllSystems (system: {
        default = dimmerFor.${system};
        static = dimmer-staticFor.${system};
      });

      checks = forAllSystems (system: {
        default = check-all.${system};
      });
    };
}
