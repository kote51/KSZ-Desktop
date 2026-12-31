# KSZ Desktop diagnostics and logs

## Log file policy

- There is one active diagnostics file: `ksz.log`.
- At application startup it is opened with truncate semantics. The previous session is replaced; logs are appended only for the lifetime of the current session.
- Portable build (`portable.flag` beside `KSZ.exe`): `data/logs/ksz.log` beside the executable.
- Installed build: `%LOCALAPPDATA%/KSZ/logs/ksz.log`. If that environment location is unavailable, the app falls back to `data/logs/ksz.log` beside the executable.
- The logger creates the directory when needed, writes UTF-8 lines, serializes concurrent writes, and flushes each event.
- Current preview logs startup, window lifecycle, runtime errors, and panic location. Debug builds enable verbose logging automatically. A release build can enable it with the `KSZ_DEBUG=1` environment variable before launch.
- The core supervisor exposes a sanitized engine-event observer for start, health-check, stop, and rollback-stop operations. Each event includes success/failure, resulting engine state, and elapsed milliseconds. The desktop logger maps Flowseal and Mihomo events into the same `ksz.log` file; raw adapter error strings are deliberately excluded from this event stream.
- When the UI/runtime starts invoking the supervisor with this sink, lifecycle events flow directly into the file. The current preview still has no live engine adapters, so it cannot yet report real Flowseal/Mihomo activity.

## Privacy and safety

- Never log passwords, subscription URLs, access tokens, private keys, controller secrets, or full imported configuration contents.
- Panic payloads are intentionally omitted; only source location is recorded.
- Future adapters must log event/stage, result, duration, and sanitized error category rather than raw command lines or configuration. Network diagnostics should add DNS, TCP, TLS, controller/API, and TUN/route stages without recording endpoints containing credentials.
- Logs are overwritten at each app launch by design. Copy the file before restarting if an earlier session must be retained.
- Log export, size limits, in-app “open log folder” action, and an in-app debug-level switch remain future work.
