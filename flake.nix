{
  description = "bevy flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      flake-utils,
      ...
    }:
    flake-utils.lib.eachDefaultSystem (
      system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };

        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" "clippy" "rustfmt" ];
        };

        linuxLibs = with pkgs; [
          alsa-lib
          vulkan-loader
          udev
          libx11
          libxcursor
          libxi
          libxrandr
          libxkbcommon
          wayland
        ];
      in
      {
        devShells.default = pkgs.mkShell {
          nativeBuildInputs = with pkgs; [
            rustToolchain
            pkg-config
            clang
            mold
          ];

          buildInputs =
            [ ]
            ++ pkgs.lib.optionals pkgs.stdenv.isLinux (linuxLibs ++ [ pkgs.vulkan-tools ]);

          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";

          LD_LIBRARY_PATH = pkgs.lib.optionalString pkgs.stdenv.isLinux (
            pkgs.lib.makeLibraryPath linuxLibs
          );
        };
      }
    );
}