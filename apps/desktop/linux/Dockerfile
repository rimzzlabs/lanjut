# The system that builds the Linux app and its packages, for
# scripts/linux-package.ts. A program needs the glibc of its build or a newer
# one, so this is the oldest system that the app supports.
FROM ubuntu:22.04

RUN apt-get update \
  && apt-get install -y --no-install-recommends \
    appstream build-essential ca-certificates curl desktop-file-utils dpkg-dev librsvg2-bin \
    pkg-config libfontconfig-dev libwayland-dev libx11-xcb-dev libxcb1-dev libxkbcommon-dev \
    libxkbcommon-x11-dev \
  && rm -rf /var/lib/apt/lists/*

# The version of rust-toolchain.toml, without the parts for Windows.
ARG RUST
ENV RUSTUP_HOME=/opt/rustup RUSTUP_TOOLCHAIN=$RUST PATH=/opt/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
  | CARGO_HOME=/opt/cargo sh -s -- -y --no-modify-path --profile minimal --default-toolchain "$RUST"
