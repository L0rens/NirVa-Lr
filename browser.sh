#!/usr/bin/env bash
set -euo pipefail
code=$(cd "$(dirname -- "$0")/browser" && pwd)
case "${1:-}" in
    --build)
        [[ $# == 1 ]] || { echo 'Используй ./browser.sh --build'; exit 2; }
        bash "$code/build.sh"
        shift
        ;;
    --install)
        [[ $# -le 2 ]] || { echo 'Используй ./browser.sh --install [АРХИВ]'; exit 2; }
        shift
        python3 "$code/install.py" -- "$@"
        shift "$#"
        ;;
esac
exec python3 "$code/start.py" "$@"
