#!/bin/sh
set -e

# Family Brain container entrypoint.
#
# Containers start as root so a host-mounted ./data directory can be made
# writable by the unprivileged app user (bind mounts do not carry ownership
# from the host). Privileges are then dropped before the real binary runs.

if [ "$(id -u)" = "0" ]; then
    mkdir -p /app/data/inbox /app/data/db
    chown -R appuser:appuser /app/data
    exec setpriv --reuid=appuser --regid=appuser --init-groups /app/brain "$@"
fi

exec /app/brain "$@"
