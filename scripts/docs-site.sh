#!/bin/sh
# Build the documentation site: static pages, with the gallery for their working examples.
#
# Usage: scripts/docs-site.sh SITE [OUT]
#   SITE is the host it will have, such as https://example.com
#   OUT is target/docs-site by default, and gets gpui/, en/gpui/ and _headers
# SOURCE=https://github.com/... adds links to the repository.
# Needs Python 3, and what scripts/web-gallery.sh needs. PAGES_ONLY=1 does not build
# the gallery again: the examples run when an earlier build has left it in target/docs-gallery.
set -eu
cd "$(dirname "$0")/.."
site=${1:?Usage: scripts/docs-site.sh SITE [OUT]}
out=${2:-target/docs-site}
gallery=target/docs-gallery
# The repository that the READMEs are exported from keeps them as templates.
readme=scripts/public/templates
[ -d "$readme" ] || readme=.

[ -n "${PAGES_ONLY:-}" ] || sh scripts/web-gallery.sh "$gallery"
data=$(mktemp)
trap 'rm -f "$data"' EXIT
cargo run --locked --quiet --features test-support -p quirekit-gallery --example guide-data > "$data"
set -- "$data" "$out" --site "$site" --readme "$readme"
[ ! -f "$gallery/gallery_bg.wasm" ] || set -- "$@" --gallery "$gallery"
[ -z "${SOURCE:-}" ] || set -- "$@" --source "$SOURCE"
python3 scripts/docs-site/build.py "$@"
