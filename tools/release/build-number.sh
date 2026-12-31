# Sourced by the build scripts, with $here set to the project folder.
TRINDLE_BUILD=${TRINDLE_BUILD:-$(cat "$here/tools/release/build-number")}
case $TRINDLE_BUILD in ''|*[!0-9]*) echo "the build number is digits only, not '$TRINDLE_BUILD'" >&2; exit 1 ;; esac
export TRINDLE_BUILD
