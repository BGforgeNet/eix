#!/bin/sh
# Installs the gate's dependency and workflow checks and the package's licence notices into /usr/local/bin, from
# their pinned releases' prebuilt binaries, each checked against a pinned checksum: the release's published one
# where it has one, else the sum of the release asset as first downloaded.
set -eu

DEST=/usr/local/bin

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

# fetch <url> <sha256> <path of the binary in the archive>
fetch() {
    curl -sfL -o "$tmp/tool.tgz" "$1"
    echo "$2  $tmp/tool.tgz" | sha256sum -c -
    tar -xzf "$tmp/tool.tgz" -C "$tmp" "$3"
    mv "$tmp/$3" "$DEST/"
    rm "$tmp/tool.tgz"
}

fetch https://github.com/EmbarkStudios/cargo-deny/releases/download/0.22.3/cargo-deny-0.22.3-x86_64-unknown-linux-musl.tar.gz \
    f035cdae94653ba549241b4ef9e442b35649e9f7f5c1ee462381571763a9ff8c \
    cargo-deny-0.22.3-x86_64-unknown-linux-musl/cargo-deny
fetch https://github.com/EmbarkStudios/cargo-about/releases/download/0.9.3/cargo-about-0.9.3-x86_64-unknown-linux-musl.tar.gz \
    3ad1e94ea1e63d69d1961f4fb15ccbbe9575d906111f96d2cb4dce6df48f71b4 \
    cargo-about-0.9.3-x86_64-unknown-linux-musl/cargo-about
fetch https://github.com/Boshen/cargo-shear/releases/download/v1.14.1/cargo-shear-x86_64-unknown-linux-musl.tar.gz \
    7b4cec5ec12e22717670721ace1edbd97a65cb9e08864466d292a3009bb85d1a \
    cargo-shear
fetch https://github.com/zizmorcore/zizmor/releases/download/v1.33.1/zizmor-x86_64-unknown-linux-gnu.tar.gz \
    3e6a301c7a820a2501915f5a9de8c0486da82bdec7965f068477538a98743d43 \
    zizmor
fetch https://github.com/rhysd/actionlint/releases/download/v1.7.12/actionlint_1.7.12_linux_amd64.tar.gz \
    8aca8db96f1b94770f1b0d72b6dddcb1ebb8123cb3712530b08cc387b349a3d8 \
    actionlint
