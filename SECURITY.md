# Security

deslop reads files and writes them back only when asked with `--write` or `strip`. It makes no network calls, runs no subprocesses, has no runtime dependencies and forbids `unsafe` code.

Image parsing checks every length against the buffer. A truncated or malformed PNG or JPEG returns an error and leaves the file untouched.

To report a problem, open a private security advisory on the repository with a sample file and the command you ran.
