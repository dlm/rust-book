{
  pkgs ? import <nixpkgs> { },
}:

pkgs.mkShell {
  name = "rust-dev-shell";

  buildInputs = [
    pkgs.rustup
    pkgs.nixfmt-rfc-style
    pkgs.jujutsu
  ];

  shellHook = ''
    echo "Rust development shell ready 🦀"
  '';
}
