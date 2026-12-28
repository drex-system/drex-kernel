{
  description = "Drex kernel";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      self,
      nixpkgs,
      rust-overlay,
    }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ (import rust-overlay) ];
      };

      rustNightly = pkgs.rust-bin.nightly.latest.default.override {
        targets = [ "x86_64-unknown-none" ];
        extensions = [
          "rust-src"
          "llvm-tools-preview"
          "rust-analyzer"
          "rustfmt"
        ];
      };
    in
    {
      devShells.${system}.default = pkgs.mkShell {
        buildInputs = [
          rustNightly
          pkgs.qemu
          pkgs.xorriso
          pkgs.limine
          pkgs.mtools
          pkgs.OVMF
          pkgs.gdb
          pkgs.lld
        ];
      };
    };
}
