# --- Development --- #
FROM docker.io/nixos/nix:latest AS dev

WORKDIR /src
COPY shell.nix .
RUN nix-shell --pure --run "rustc --version && cargo --version && mold --version"

CMD [ "nix-shell", "--pure", "--run", "cargo watch -x run -- serve" ]

# ---   Release   --- #
FROM docker.io/istio/distroless:latest
