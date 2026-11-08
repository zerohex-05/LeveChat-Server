let
  unstable = import (fetchTarball
    "https://github.com/NixOS/nixpkgs/archive/nixpkgs-unstable.tar.gz") { };

  rustFromUnstable = final: prev: {
    inherit (unstable)
      rustc
      cargo
      clippy
      rustfmt
      rust-analyzer
      rustPlatform
      ;
  };
in
{
  pkgs ? import <nixpkgs> { overlays = [ rustFromUnstable ]; },
}:
pkgs.mkShell {
  # Packages
  buildInputs = with pkgs; [
    # C/C++
    clang
    lldb
    mold

    # Containers
    docker-compose

    # Rust (from nixpkgs-unstable via overlay)
    cargo
    rustc
    clippy
    rustfmt
    rust-analyzer
  ];

  # Rust Source (also comes from unstable, so it matches rustc)
  RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";

  # Commands
  shellHook = ''
    export PATH="$HOME/.cargo/bin:$PATH"
    export RUST_LOG=debug

    echo "🔧 ===- LeveChat Server Development Environment -=== 🔧"
    echo " • Clang, Cargo, RustC"
    echo " • LLDB Debugger"
    echo " • Rust LSP"
  '';
}
