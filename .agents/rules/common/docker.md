# Docker & Network Constraints

> On demand (not mounted in `instructions[]` unless a container workflow is in play).

## Container builds

- The native-cargo + npm fallback (R2) exists precisely so a build does not depend on pixi inside a
  container. Document both paths; never make pixi the only way to build.
- Do not install debug tools per-container; add them in the Dockerfile dev target.

## Network tooling (bash)

- `curl` against local services must use `--noproxy "*"` when an `http_proxy` is set, or localhost
  requests hang through the proxy.
- Container tcpdump filters must account for NAT: distinguish traffic by source port, not source IP.

## Process management

- NEVER `pgrep -f` / `pkill -f` with a pattern that matches your own shell command line (self-kill).
  Use `pgrep -x <exact-process-name>` or exclude your own PID.
- Killing + relaunching in one shell command can kill the just-started process; launch with
  `setsid nohup ... < /dev/null & disown` and verify in a separate call.