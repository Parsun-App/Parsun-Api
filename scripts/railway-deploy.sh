#!/bin/sh
set -eu

: "${RAILWAY_SERVICE:?RAILWAY_SERVICE is required}"

RAILWAY_ENVIRONMENT="${RAILWAY_ENVIRONMENT:-production}"

rm -rf dist/ target/ .git/ node_modules/ 2>/dev/null || true
echo "Deploying ${RAILWAY_SERVICE} (context: $(du -sh . | cut -f1))"

set -- --service "$RAILWAY_SERVICE" --environment "$RAILWAY_ENVIRONMENT" --ci

if [ -n "${RAILWAY_PROJECT_ID:-}" ]; then
  set -- "$@" --project "$RAILWAY_PROJECT_ID"
fi

railway up "$@"
