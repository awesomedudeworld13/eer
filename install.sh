#!/bin/sh
# Installs Eer for this user, or brings it up to date. Nothing needs administrator rights.
#
#   ./install.sh                 from a copy of the repository: builds it if Rust is there
#   curl -fsSL .../install.sh | sh     downloads the newest version
#
# EER_BIN is the folder for the program `eer` (default: ~/.local/bin). EER_NO_PATH=1 leaves the
# settings of the shell alone. EER_URL is another place to download from.
set -eu

repository=awesomedudeworld13/eer

say() { printf '%s\n' "$*"; }
fail() { printf 'error: %s\n' "$*" >&2; exit 1; }
has() { command -v "$1" >/dev/null 2>&1; }

download() { # what
    if [ -n "${EER_URL:-}" ] || ! has gh || ! gh auth status >/dev/null 2>&1; then
        url=${EER_URL:-https://github.com/$repository/releases/download/latest}/$1
        if has curl; then curl -fsSL "$url" -o "$work/$1" 2>/dev/null
        elif has wget; then wget -qO "$work/$1" "$url" 2>/dev/null
        else fail "this needs curl or wget"
        fi
    else
        # This also works as long as the repository is private.
        gh release download latest -R "$repository" -p "$1" -D "$work" 2>/dev/null
    fi
}

get_binary() {
    file=eer-$machine-linux
    say "Downloading Eer ..."
    download "$file" && download "$file.sha256" || return 1
    (cd "$work" && sha256sum -c "$file.sha256" >/dev/null 2>&1) || fail "the download is damaged; please try again"
    mv "$work/$file" "$work/eer"
}

build_here() { # folder
    say "Building Eer from $1 ..."
    EER_COMMIT=$(git -C "$1" rev-parse --short HEAD 2>/dev/null || true)
    export EER_COMMIT
    (cd "$1" && cargo build --release --quiet) || fail "the build failed"
    cp "${CARGO_TARGET_DIR:-$1/target}/release/eer" "$work/eer"
}

add_to_path() {
    case ":$PATH:" in *":$bin:"*) return ;; esac
    is_new=1
    [ -z "${EER_NO_PATH:-}" ] || return 0
    line="export PATH=\"$bin:\$PATH\""
    case "${SHELL:-}" in
        */zsh) settings=${ZDOTDIR:-$HOME}/.zshrc ;;
        */bash) settings=$HOME/.bashrc ;;
        */fish) settings=${XDG_CONFIG_HOME:-$HOME/.config}/fish/conf.d/eer.fish; line="set -gx PATH \"$bin\" \$PATH" ;;
        *) settings=$HOME/.profile ;;
    esac
    if ! grep -qsF "$line" "$settings"; then
        mkdir -p "$(dirname "$settings")"
        printf '\n# Eer\n%s\n' "$line" >> "$settings"
        say "Added $bin to PATH in $settings"
    fi
}

compiler_hint() {
    if has apt-get; then say "    sudo apt install clang"
    elif has dnf; then say "    sudo dnf install clang"
    elif has pacman; then say "    sudo pacman -S clang"
    elif has zypper; then say "    sudo zypper install clang"
    elif has apk; then say "    sudo apk add clang gcc musl-dev linux-headers"
    else say "    (install clang or gcc with your package manager)"
    fi
}

main() {
    case $(uname -s) in
        Linux) ;;
        Darwin) fail "Eer only runs on Linux so far, not on macOS" ;;
        *) fail "Eer only runs on Linux so far; on Windows, use it inside WSL (https://learn.microsoft.com/windows/wsl/install)" ;;
    esac
    case $(uname -m) in
        x86_64 | amd64) machine=x86_64 ;;
        aarch64 | arm64) machine=aarch64 ;;
        *) fail "there is no Eer for a processor of the kind $(uname -m)" ;;
    esac
    bin=${EER_BIN:-$HOME/.local/bin}
    is_new=
    work=$(mktemp -d)
    trap 'rm -rf "$work"' EXIT
    trap 'exit 1' HUP INT TERM

    # Read from a pipe, the script is in no folder.
    case $0 in
        *install.sh) here=$(cd "$(dirname "$0")" && pwd) ;;
        *) here= ;;
    esac
    if [ -f "$here/runtime/eer_rt.c" ] && has cargo; then
        build_here "$here"
    elif ! get_binary; then
        if [ -f "$here/runtime/eer_rt.c" ]; then
            fail "there is nothing to download yet. To build Eer, get Rust from https://rustup.rs and run this again"
        fi
        fail "cannot download Eer. If the repository is private, log in with \`gh auth login\` first, or clone it and run ./install.sh there"
    fi
    chmod 755 "$work/eer"
    version=$("$work/eer" --version) || fail "the program does not run on this computer"

    mkdir -p "$bin"
    # In one step, so that it also works while `eer` is running.
    cp "$work/eer" "$bin/.eer.new" && mv -f "$bin/.eer.new" "$bin/eer"
    say "Installed $version in $bin"
    add_to_path

    printf 'void main() { print("Eer works."); }\n' > "$work/hello.eer"
    if ! "$bin/eer" run "$work/hello.eer" 2> "$work/problem"; then
        say ""
        if has clang || has gcc || has cc; then
            say "But a first program does not run yet:"
            sed 's/^/    /' "$work/problem"
            say "Perhaps the C compiler is not complete. This installs all of it:"
        else
            say "One thing is missing: Eer needs a C compiler. This installs it:"
        fi
        compiler_hint
    fi
    say ""
    [ -z "$is_new" ] || say "Open a new terminal first, so that it finds \`eer\`."
    say "Try it: put this into hello.eer, and run \`eer hello.eer\`"
    say "    void main() { print(\"Hello!\"); }"
}

# At the very end, so that a download that breaks off does nothing.
main
