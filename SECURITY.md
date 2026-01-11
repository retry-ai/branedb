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

- **Use a reverse proxy** (nginx, Caddy) with TLS for production deployments
- **Bind to localhost** (`BRANEDB_BIND=127.0.0.1`) if only local access is needed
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
| `BRANEDB_ADMIN_TOKEN` | Required for authentication on network interfaces | None (open access) |
| `BRANEDB_BIND` | Bind address | `0.0.0.0` |
| `BRANEDB_CORS_ORIGINS` | Comma-separated list of allowed origins, or `*` | Restrictive |
| `BRANEDB_ADMIN_UI` | Enable admin UI | `true` |

## Known Security Considerations

1. **SQLite database files** are not encrypted at rest. Use filesystem encryption if needed.
2. **API tokens** are stored as SHA256 hashes. Original tokens cannot be recovered.
3. **Scoped tokens** are stored in memory and do not persist across restarts.
