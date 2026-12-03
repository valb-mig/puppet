[parallel]
dev: _serve _web

_serve:
    cargo run -- serve

_web:
    pnpm -C web dev

build:
    pnpm -C web install --frozen-lockfile
    pnpm -C web build
    cargo build --release

install:
    ./deploy/install.sh

check:
    pnpm -C web check
    cargo check

sweep:
    cargo sweep --time 14
