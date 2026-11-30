# Security policy

## Supported versions

The latest released version of the crate `liveactivity` receives security fixes, released as a new version.

## Reporting a vulnerability

Report it privately through GitHub:
[Security → Report a vulnerability](https://github.com/1eedaegon/liveactivity-rs/security/advisories/new).
Do not open a public issue for it.

Say what an attacker can do, on which version, and how to reproduce it. In scope are a request or a push payload
that gets past the contract's validation, a way to read or change another activity's record or layout, the files
the Android backend keeps, and what the push sender (feature `server`) does with an APNs key or an FCM service
account.

You will get an answer within a week. Once a fix is released, the advisory is published with credit to you,
unless you ask otherwise.
