#!/usr/bin/env bash
# Keeps the crm-rust web server running on the staging box. Linger is off there, so there is no systemd user
# service: cron runs this @reboot and every minute; it starts the server when nothing listens on the port.
# `watchdog.sh restart` stops the running server first (used by deploys).
set -euo pipefail

APP_DIR=${APP_DIR:-$HOME/crm-rust}
PORT=${PORT:-8202}
PIDFILE=$APP_DIR/storage/crm-rust.pid
LOG=$APP_DIR/storage/logs/server.log

mkdir -p "$APP_DIR/storage/logs"
exec 9>"$APP_DIR/storage/watchdog.lock"
flock -n 9 || exit 0

running() { [ -f "$PIDFILE" ] && kill -0 "$(cat "$PIDFILE")" 2>/dev/null; }

if [ "${1:-}" = restart ] && running; then
    kill "$(cat "$PIDFILE")"
    for _ in $(seq 1 30); do running || break; sleep 1; done
fi

running && exit 0

cd "$APP_DIR/current"
nohup ./crm-rust serve >>"$LOG" 2>&1 &
echo $! >"$PIDFILE"
