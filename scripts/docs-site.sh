#!/bin/sh
# Build the documentation site: static pages, with the gallery for their working examples.
#
# Usage: scripts/docs-site.sh SITE [OUT]
#   SITE is the address it will have, such as https://example.com
#   OUT is target/docs-site by default
# Needs Python 3, and what scripts/web-gallery.sh needs. With PAGES_ONLY=1 it
# leaves the gallery in OUT as it is.
set -eu
cd "$(dirname "$0")/.."
site=${1:?Usage: scripts/docs-site.sh SITE [OUT]}
out=${2:-target/docs-site}
# The repository that the READMEs are exported from keeps them as templates.
readme=scripts/public/templates
[ -d "$readme" ] || readme=.

mkdir -p "$out"
data=$(mktemp)
trap 'rm -f "$data"' EXIT
cargo run --locked --quiet --features test-support -p quirekit-gallery --example guide-data > "$data"
python3 scripts/docs-site/build.py "$data" "$out" --site "$site" --readme "$readme"
[ -n "${PAGES_ONLY:-}" ] || sh scripts/web-gallery.sh "$out/gallery"
