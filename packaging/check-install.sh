#!/usr/bin/env bash
# BuildWiz runs this after install.sh, with the installed program and its home folder.
set -euo pipefail
home=$2
for command in spacewiz-scan swz; do
    scanner=$home/.local/bin/$command
    [[ "$("$scanner" --version)" == "spacewiz-scan $APP_VERSION" ]]
    python3 -B "$APP_ROOT/scripts/check-scanner.py" "$scanner"
    if [[ "$(uname -s)" == Darwin ]]; then [[ "$(readlink "$scanner")" == "$(dirname "$1")/$command" ]]; fi
done
if [[ "$(uname -s)" == Linux ]]; then
    data=$home/.local/share
    cmp "$APP_ROOT/assets/spacewiz.svg" "$data/icons/hicolor/scalable/apps/org.spacewiz.SpaceWiz.svg"
    for document in LICENSE NOTICE; do cmp "$APP_ROOT/$document" "$data/doc/spacewiz/$document"; done
fi
