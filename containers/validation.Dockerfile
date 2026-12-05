FROM rust:1.100.0

RUN rustup component add rustfmt clippy \
    && apt-get update \
    && apt-get install -y --no-install-recommends \
        clang libclang-dev libgtk-4-dev libv4l-dev pkg-config xauth xvfb \
    && rm -rf /var/lib/apt/lists/*

ENV GDK_BACKEND=x11
ENV CARGO_HOME=/cache/cargo
ENV CARGO_TARGET_DIR=/cache/target
WORKDIR /work
CMD ["sh", "-c", "tar -C /src --exclude=./.git --exclude=./target -cf - . | tar -xmf - && cargo fmt --check && cargo clippy --locked --all-targets -- -D warnings && cargo build --locked && xvfb-run -a cargo test --locked -- --test-threads=1"]
