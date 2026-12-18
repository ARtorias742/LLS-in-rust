# OWASP Top 10 (2021) Checklist — LLS-in-rust

| Risk | Status | Notes |
|---|---|---|
| A01 Broken Access Control | ✅ N/A | Local CLI/library. |
| A02 Cryptographic Failures | ✅ | No secrets; gitleaks in CI. |
| A03 Injection | ✅ | No parsing of untrusted commands; CLI validates arguments. |
| A04 Insecure Design | ✅ | Bounded buffer applies backpressure; no unbounded allocation. |
| A05 Security Misconfiguration | ✅ | Non-root container; release profile strips symbols. |
| A06 Vulnerable Components | ✅ | Zero external crates; cargo audit in CI. |
| A07 Auth Failures | ✅ N/A | No authentication. |
| A08 Software/Data Integrity | ✅ | `Cargo.lock` committed; `--locked` builds. |
| A09 Logging Failures | ✅ | Errors to stderr; no secrets logged. |
| A10 SSRF | ✅ N/A | No network I/O. |
