[parallel]
dev: _serve _web

_serve:
    cargo run

_web:
    pnpm -C web dev

build:
    pnpm -C web install
    pnpm -C web build
    cargo build --release

install:
    ./deploy/install.sh

check:
    pnpm -C web check
    cargo check
