cargo build --release
install -Dm755 target/release/gbar ~/.local/bin/gbar
systemctl --user restart gbar.service
