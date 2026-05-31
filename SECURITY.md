# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.4.x   | :white_check_mark: |
| < 0.4   | :x:                |

## Reporting a Vulnerability

We take security seriously. If you discover a security vulnerability in BraneDB, please report it responsibly.

### How to Report

1. **Do NOT open a public GitHub issue** for security vulnerabilities
2. Email security concerns to the maintainers privately
3. Include as much detail as possible:
   - Description of the vulnerability
   - Steps to reproduce
   - Potential impact
   - Any suggested fixes

### What to Expect

- We will acknowledge receipt within 48 hours
- We will provide an initial assessment within 7 days
- We will work with you to understand and resolve the issue
- Once fixed, we will publicly acknowledge your contribution (unless you prefer otherwise)

## Security Best Practices for Deployment

### Authentication

- **Always set `BRANEDB_ADMIN_TOKEN`** when deploying to network-accessible servers
- Use strong, randomly generated tokens (minimum 32 characters)
- Store tokens securely (use environment variables, not command line arguments)

### Network Security

- **Secure by default**: BraneDB binds to `127.0.0.1` (loopback) by default. On
  localhost it runs open (no token required) for zero-config desktop/edge use,
  but it is **not** reachable from the network unless you change the bind address.
- **Exposing to the network requires a conscious choice.** If you set
  `BRANEDB_BIND` to a non-loopback address (e.g. `0.0.0.0`), the server **refuses
  to start** unless you either set `BRANEDB_ADMIN_TOKEN` (recommended) or
  explicitly set `BRANEDB_ALLOW_OPEN_NETWORK=true` to run open on the network.
- **Use a reverse proxy** (nginx, Caddy) with TLS for production deployments
- Configure firewall rules to restrict access to trusted networks

### CORS Configuration

- Set `BRANEDB_CORS_ORIGINS` to specific allowed origins in production
- Avoid using `*` (wildcard) in production environments

### Admin UI

- Disable the admin UI (`BRANEDB_ADMIN_UI=false`) if not needed
- Ensure the admin UI is only accessible to authorized users

## Environment Variables Reference

| Variable | Description | Default |
|----------|-------------|---------|
| `BRANEDB_ADMIN_TOKEN` | Required for authentication on network interfaces | None (open on loopback) |
| `BRANEDB_BIND` | Bind address | `127.0.0.1` (loopback) |
| `BRANEDB_ALLOW_OPEN_NETWORK` | Allow running open (no token) on a non-loopback bind; otherwise the server refuses to start in that configuration | `false` |
| `BRANEDB_CORS_ORIGINS` | Comma-separated list of allowed origins, or `*` | Restrictive |
| `BRANEDB_ADMIN_UI` | Enable admin UI | `true` |

## Known Security Considerations

1. **SQLite database files** are not encrypted at rest. Use filesystem encryption if needed.
2. **API tokens** are stored as SHA256 hashes. Original tokens cannot be recovered.
3. **Scoped tokens** are stored in memory and do not persist across restarts.
