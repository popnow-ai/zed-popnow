# Security Policy

## Supported Versions

Security updates are provided for the latest release of `zed-popnow`.

## Reporting a Vulnerability

Please do **not** open a public GitHub issue for security vulnerabilities.

Report security issues directly to PopNow AI, LLC at **support@popnow.ai** with:

- A description of the vulnerability and its potential impact.
- Reproduction steps and your Zed version.

We will acknowledge receipt within 3 business days and coordinate a fix and disclosure timeline.

## API Key Handling

- This extension reads `popnow_api_key` strictly from Zed's `ContextServerSettings` and passes it only to the spawned `@popnow/mcp` child process via `POPNOW_API_KEY`. It never inspects the ambient process environment.
- Create dedicated keys with spend caps at <https://popnow.ai/api/console/keys>.
