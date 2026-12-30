#!/usr/bin/env bash
# Runs a command with the variables from the .env file in the repository root, for example:
#
#   ./scripts/with_env.sh flutter run -d linux
#
# A variable that is already set in the shell keeps its value.
set -euo pipefail

if [ $# -eq 0 ]; then
    echo "Usage: $0 <command> [arguments...]" >&2
    exit 1
fi

ENV_FILE="$(cd "$(dirname "$0")/.." && pwd)/.env"
if [ ! -f "$ENV_FILE" ]; then
    echo "$ENV_FILE does not exist. Copy .env.example to .env and edit it." >&2
    exit 1
fi

ALREADY_SET="$(export -p)"
set -a
# shellcheck source=/dev/null
source "$ENV_FILE"
set +a
eval "$ALREADY_SET"

exec "$@"
