Fixed

- The default data directory on Windows is `%LOCALAPPDATA%\honk`. A remote rule set no longer fails to start with "Access is denied" when `experimental.runtime.data_dir` is not set.
- On Windows, HTTPS downloads of rule sets and subscriptions trust the bundled WebPKI root certificates. They used to refuse public servers. The client no longer reads `SSL_CERT_FILE` and `SSL_CERT_DIR` there.
