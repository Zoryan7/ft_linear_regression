#!/bin/sh
set -eu

action=${1:-}
case "$action" in
	install|uninstall) ;;
	*) printf '%s\n' 'Usage: sh scripts/rust.sh install|uninstall' >&2; exit 1 ;;
esac

printf '42 login: '
IFS= read -r login
case "$login" in
	''|*[!a-zA-Z0-9_-]*)
		printf '%s\n' 'Invalid login. Use letters, digits, hyphens or underscores.' >&2
		exit 1
		;;
esac

rust_root="/goinfre/$login"
bashrc="$HOME/.bashrc"
block_begin='# >>> ft_linear_regression Rust >>>'
block_end='# <<< ft_linear_regression Rust <<<'

export CARGO_HOME="$rust_root/.cargo"
export RUSTUP_HOME="$rust_root/.rustup"
export PATH="$CARGO_HOME/bin:$PATH"

# Remove the project's Rust block while keeping the rest of .bashrc.
remove_config()
{
	[ -f "$bashrc" ] || return 0
	temp_file=$(mktemp)
	trap 'rm -f "$temp_file"' 0
	sed "/^$block_begin$/,/^$block_end$/d" "$bashrc" > "$temp_file"
	cat "$temp_file" > "$bashrc"
}

case "$action" in
	install)
		[ -d "$rust_root" ] || { printf 'Directory not found: %s\n' "$rust_root" >&2; exit 1; }

		installer=$(curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs)
		printf '%s\n' "$installer" | sh -s -- -y --no-modify-path --profile minimal --default-toolchain stable
		"$CARGO_HOME/bin/cargo" --version

		remove_config
		cat >> "$bashrc" <<EOF
$block_begin
export CARGO_HOME="$CARGO_HOME"
export RUSTUP_HOME="$RUSTUP_HOME"
export PATH="$CARGO_HOME/bin:\$PATH"
$block_end
EOF
		printf '\nRust installed in %s.\n' "$rust_root"
		printf '%s\n' 'Run source ~/.bashrc in Bash before using make predict or make train.'
		;;
	uninstall)
		"$CARGO_HOME/bin/rustup" self uninstall -y
		if [ -f "$bashrc" ] && sed -n "/^$block_begin$/,/^$block_end$/p" "$bashrc" | grep -Fqx "export CARGO_HOME=\"$CARGO_HOME\""; then
			remove_config
		fi
		printf '\nRust uninstalled for %s. Open a new terminal to reload your environment.\n' "$login"
		;;
esac
