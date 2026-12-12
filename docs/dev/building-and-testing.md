# Building and Testing

Run the [development checks](setup.md). Unit tests cover the picker and
compose table. The conformance checker sends framed requests to the release
worker on fd 3 and checks the manifest, mode, key handling, and shutdown.

For interactive testing, follow [How to Use Compose Mode](../how-to/enable-compose-mode.md).
