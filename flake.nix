{
  description = "Control the brightness of your screen";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    fenix.url = "github:nix-community/fenix";
    naersk.url = "github:nix-community/naersk";
  };

  outputs = { self, nixpkgs, fenix, naersk, ... }:
    let
      name = "dimmer";
      supportedSystems = ["x86_64-linux" "aarch64-linux"];
      forAllSystems  = nixpkgs.lib.genAttrs supportedSystems;
      nixpkgsFor = forAllSystems (system: import nixpkgs { inherit system; overlays = [ self.overlays.${system}.default ];});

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
      overlays = forAllSystems (system: {
        default = final: prev: {
          ${name} = nixpkgsFor.${system}.callPackage ./default.nix { inherit naersk; };
          "${name}-static" = nixpkgsFor.${system}.callPackage ./static.nix { inherit naersk fenix; };
        };
      });

      packages = forAllSystems (system: {
        "${name}" = nixpkgsFor.${system}.${name};
        default = nixpkgsFor.${system}.${name};
        static = nixpkgsFor.${system}."${name}-static";
      });

      checks = forAllSystems (system: {
        default = check-all.${system};
      });

      devShells = forAllSystems (system: with nixpkgsFor.${system}; {
        default = mkShell {
          inputsFrom = [ "${name}" ];
          buildInputs = [
            toolchainDevFor.${system}
            udev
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
    };
}
