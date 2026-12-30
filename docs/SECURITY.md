# Security and safety

- Never log subscription URLs, proxy credentials, API secrets, private keys, or sensitive configuration payloads.
- Bind management APIs to loopback or a Windows named pipe where supported; authenticate controller requests.
- Treat imported profiles and scripts as untrusted input.
- Do not silently alter DNS, routes, proxy settings, firewall rules, services, or driver installation state.
- Apply network changes as reversible transactions with pre-change snapshots and verification.
- On failure, restore the previous known-good state and report which rollback steps succeeded.
