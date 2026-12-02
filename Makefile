SHELL := /bin/sh

help:
	@printf '%s\n' \
		'Available commands:' \
		'  make predict       Runs prediction.' \
		'  make train         Runs training.' \
		'  make error         Runs error displays.' \
		'  make graph         create the graph.' \
		'  make help          Displays this help (default command).' \
		'  make install       Prompts for a login and installs Rust in /goinfre/<login>.' \
		'  make uninstall     Prompts for a login and removes its Rust installation.' \
		'' \
		'Installation: configures ~/.bashrc for Rust.' \
		'Uninstallation: removes the .cargo and .rustup directories for the entered login.'

predict:
	cargo run --bin predict -q

train:
	cargo run --bin train -q

error:
	cargo run --bin mse -q

graph:
	cargo run --bin graph -q

install:
	@sh scripts/rust.sh install

uninstall:
	@sh scripts/rust.sh uninstall


.PHONY: predict train error help install uninstall
