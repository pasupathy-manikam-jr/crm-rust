#!/usr/bin/env bash
# Keeps the crm-rust web server running on the staging box. Linger is off there, so there is no systemd user
# service: cron runs this @reboot and every minute; it starts whichever process isn't running.
# `watchdog.sh restart` stops them first (used by deploys).
set -euo pipefail

APP_DIR=${APP_DIR:-$HOME/crm-rust}
PORT=${PORT:-8202}

mkdir -p "$APP_DIR/storage/logs"
exec 9>"$APP_DIR/storage/watchdog.lock"
flock -n 9 || exit 0

# Each process has its own pidfile: the web server, the scheduler (cases:escalate, contracts:remind, mail:sync)
# and the queue worker (webhooks, quote drafting, queued mail).
running() { [ -f "$1" ] && kill -0 "$(cat "$1")" 2>/dev/null; }

keep() {
    local name=$1 pidfile=$APP_DIR/storage/crm-rust-$1.pid
    shift
    if [ "$RESTART" = 1 ] && running "$pidfile"; then
        kill "$(cat "$pidfile")"
        for _ in $(seq 1 30); do running "$pidfile" || break; sleep 1; done
    fi
    running "$pidfile" && return 0
    (cd "$APP_DIR/current" && nohup ./crm-rust "$@" >>"$APP_DIR/storage/logs/$name.log" 2>&1 & echo $! >"$pidfile")
}

RESTART=0
[ "${1:-}" = restart ] && RESTART=1

keep server serve
keep scheduler schedule:work
keep queue queue:work
