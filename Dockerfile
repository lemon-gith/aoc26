# Dev container for this repo: the Rust toolchain, clippy, bacon and the `aoc` helper
# all live in here, so nothing needs installing on your machine except Docker.
# You normally don't build this by hand: `./start` does it.

# Pinned to an exact image (the digest), not just the tag. Docker Hub republishes tags like
# this one regularly; with only the tag, every build checks Docker Hub, and whenever the
# tag has moved it re-downloads the base and rebuilds every step below. The pin means the
# build never needs the network once the base is downloaded, and everyone gets the same image.
# To update: `docker buildx imagetools inspect rust:<version>-slim-trixie` and copy the
# top "Digest:" line (the multi-platform one, so it works on Intel and Apple Silicon).
FROM rust:1.100-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578

RUN apt-get update \
 && apt-get install -y --no-install-recommends git ca-certificates less procps \
 && rm -rf /var/lib/apt/lists/*

# rust-analyzer + rust-src are for editors attached to the container
RUN rustup component add clippy rustfmt rust-analyzer rust-src

# The helper, installed as `aoc`. `./start` rebuilds this layer whenever aoc_helper/ changes.
COPY aoc_helper /opt/aoc_helper
RUN cargo install --locked --path /opt/aoc_helper --root /usr/local \
 && rm -rf /opt/aoc_helper /usr/local/cargo/registry

# Run as your own user id, so files created in the mounted repo belong to you
ARG UID=1000
ARG GID=1000
RUN groupadd -o -g "$GID" aoc \
 && useradd -o -m -u "$UID" -g "$GID" -s /bin/bash aoc \
 && mkdir -p /home/aoc/.cargo /home/aoc/target \
 && chown -R "$UID:$GID" /home/aoc \
 && printf '%s\n' \
    'echo -e "\e[1;36maoc\e[0m is ready: try \e[1maoc status\e[0m, \e[1maoc day 1\e[0m or \e[1maoc watch\e[0m (\e[1maoc help\e[0m for more)"' \
    >> /home/aoc/.bashrc

# login shells (some editors use them) reset PATH, so put cargo back on it there too
RUN echo 'export PATH=/usr/local/cargo/bin:$PATH' > /etc/profile.d/cargo.sh

USER aoc
# The toolchain stays in /usr/local; downloaded crates and build output go to volumes
ENV CARGO_HOME=/home/aoc/.cargo \
    CARGO_TARGET_DIR=/home/aoc/target \
    PATH=/usr/local/cargo/bin:$PATH \
    AOC_ROOT=/aoc
WORKDIR /aoc
