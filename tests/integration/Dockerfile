FROM rust:1-bookworm
RUN apt-get update -qq && apt-get install -y -qq systemd systemd-sysv dbus dbus-user-session polkitd mingw-w64 >/dev/null && rustup component add clippy rustfmt && rustup target add x86_64-pc-windows-gnu
