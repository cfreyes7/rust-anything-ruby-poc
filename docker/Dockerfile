# Ruby 3.3 + Rust stable + rust-anything 5.1.1 (upstream 5e35451) with the two Ruby fixes from patches/.
FROM ruby:3.3-bookworm
RUN apt-get update && apt-get install -y --no-install-recommends \
      clang libclang-dev build-essential curl git jq hyperfine ca-certificates \
    && rm -rf /var/lib/apt/lists/*
RUN curl --retry 5 -sSf https://sh.rustup.rs -o /tmp/rustup.sh \
    && sh /tmp/rustup.sh -y --profile minimal --component rustfmt,clippy \
    && rm /tmp/rustup.sh
ENV PATH=/root/.cargo/bin:$PATH
COPY patches/ /tmp/patches/
RUN git clone https://github.com/erkamyaman/rust-anything.git /opt/rust-anything \
    && cd /opt/rust-anything \
    && git checkout 5e3545106142a2c3d20f5060f9869479d7aae501 \
    && for p in /tmp/patches/*.patch; do git apply --exclude=CHANGELOG.md "$p"; done \
    && cargo install --locked --path . \
    && rm -rf /opt/rust-anything/target /root/.cargo/registry
WORKDIR /work/poc
